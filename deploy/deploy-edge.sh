#!/usr/bin/env sh
set -eu

# Reusable pure-POSIX deployment script using Nix + Nomos (`nomos-cell nix-switch`)
# with manifest checks, optional VM verification, post-switch health/HTTP checks,
# and automatic rollback to the previous NixOS generation on any failure.
#
# Usage:
#   sh deploy/deploy-edge.sh <host> [--host-nix <path>] [--url <https://...>] [--skip-vm] [--offload]

if [ "$#" -lt 1 ]; then
  echo "usage: sh deploy/deploy-edge.sh <host> [--host-nix <path>] [--url <https://...>] [--skip-vm] [--offload]" >&2
  exit 2
fi

HOST="$1"
shift

HOST_NIX="nix/hosts/local/${HOST}.nix"
SITE_URL=""
SKIP_VM=0
OFFLOAD=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --host-nix)
      [ "$#" -ge 2 ] || { echo "missing value for --host-nix" >&2; exit 2; }
      HOST_NIX="$2"
      shift 2
      ;;
    --url)
      [ "$#" -ge 2 ] || { echo "missing value for --url" >&2; exit 2; }
      SITE_URL="${2%/}"
      shift 2
      ;;
    --skip-vm)
      SKIP_VM=1
      shift
      ;;
    --offload)
      OFFLOAD=1
      shift
      ;;
    -h|--help)
      echo "usage: sh deploy/deploy-edge.sh <host> [--host-nix <path>] [--url <https://...>] [--skip-vm] [--offload]"
      exit 0
      ;;
    *)
      echo "unknown option: $1" >&2
      exit 2
      ;;
  esac
done

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
REPO_ROOT="$(CDPATH= cd -- "${SCRIPT_DIR}/.." && pwd)"
cd "$REPO_ROOT"

NOMOS_DIR="${NOMOS_DIR:-$(CDPATH= cd -- "${REPO_ROOT}/../MoiricDev/Nomos" 2>/dev/null && pwd || printf '%s' "${REPO_ROOT}/../MoiricDev/Nomos")}"
FABRICO11Y_DIR="${FABRICO11Y_DIR:-$(CDPATH= cd -- "${REPO_ROOT}/../MoiricDev/FabricO11y" 2>/dev/null && pwd || printf '%s' "${REPO_ROOT}/../MoiricDev/FabricO11y")}"

if [ -d /data/tmp ] && [ -w /data/tmp ]; then
  TMP_BASE="/data/tmp"
else
  TMP_BASE="${HOME}/.cache/mosoti-web-tmp"
  mkdir -p "$TMP_BASE"
fi

if [ -z "${CARGO_TARGET_DIR:-}" ]; then
  if [ -d /data ]; then
    CARGO_TARGET_DIR="/data/cargo-target/mosoti-web"
  else
    CARGO_TARGET_DIR="${HOME}/.cache/mosoti-web-target"
  fi
fi

# Resolve host nix path relative to repo root if relative
case "$HOST_NIX" in
  /*) HOST_NIX_ABS="$HOST_NIX" ;;
  *) HOST_NIX_ABS="${REPO_ROOT}/${HOST_NIX}" ;;
esac

[ -f "$HOST_NIX_ABS" ] || { echo "error: host Nix config not found: $HOST_NIX_ABS" >&2; exit 1; }
[ -d "$NOMOS_DIR" ] || { echo "error: NOMOS_DIR not found: $NOMOS_DIR" >&2; exit 1; }
[ -d "$FABRICO11Y_DIR" ] || { echo "error: FABRICO11Y_DIR not found: $FABRICO11Y_DIR" >&2; exit 1; }

WRAPPER_DIR="${TMP_BASE}/deploy-host-${HOST}-$$"
OUT_LINK="${TMP_BASE}/${HOST}-toplevel"
LIVE_TMP="${TMP_BASE}/deploy-check-${HOST}-$$"
cleanup() {
  rm -rf "$WRAPPER_DIR" "$LIVE_TMP"
}
trap cleanup EXIT

# Pure-POSIX JSON string field extractor for flat manifest.json objects
manifest_get() {
  file="$1"
  key="$2"
  sed -n "s/.*\"${key}\"[[:space:]]*:[[:space:]]*\"\([^\"]*\)\".*/\1/p" "$file" | head -n 1
}

verify_manifest() {
  manifest="$1"
  static_dir="$2"
  [ -s "$manifest" ] || { echo "error: missing or empty manifest: $manifest" >&2; return 1; }
  for key in init_js font_woff2 font_sans_woff2 font_display_woff2 wasm wasm_js; do
    val="$(manifest_get "$manifest" "$key")"
    [ -n "$val" ] || { echo "error: manifest missing key '${key}' in $manifest" >&2; return 1; }
    case "$key" in
      init_js)
        case "$val" in
          /static/init.*) ;;
          *) echo "error: manifest init_js must start with /static/init., got: $val" >&2; return 1 ;;
        esac
        ;;
    esac
    if [ -n "$static_dir" ]; then
      rel="${val#/static/}"
      for ext in "" ".zst" ".gz"; do
        [ -s "${static_dir}/${rel}${ext}" ] || { echo "error: missing static asset: ${static_dir}/${rel}${ext}" >&2; return 1; }
      done
    fi
  done
}

rollback() {
  reason="$1"
  echo "[rollback] Post-switch check failed (${reason}); rolling back ${HOST} to ${PREV_SYSTEM}..." >&2
  ssh "$HOST" "sudo nomos-cell nix-switch --toplevel '${PREV_SYSTEM}' --action switch || sudo '${PREV_SYSTEM}/bin/switch-to-configuration' switch"
  exit 1
}

echo "[1/9] Recording live rollback anchor on ${HOST}..."
PREV_SYSTEM="$(ssh "$HOST" 'readlink -f /run/current-system')"
echo "      PREV_SYSTEM=${PREV_SYSTEM}"

echo "[2/9] Building WASM bundle and precompressed static assets..."
nice -n 10 env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR="$CARGO_TARGET_DIR" CUDA_VISIBLE_DEVICES="" \
  cargo run --locked -p xtask -- build-wasm

echo "[3/9] Validating dist/static/manifest.json and precompressed companions..."
verify_manifest "${REPO_ROOT}/dist/static/manifest.json" "${REPO_ROOT}/dist/static"
echo "      manifest and .zst/.gz assets verified"

if [ "$SKIP_VM" -eq 0 ]; then
  echo "[4/9] Running Nix caddy-validate and vm-edge-e2e checks..."
  nix build --dry-run "path:.#checks.x86_64-linux.vm-edge-e2e" \
    --override-input nomos "path:${NOMOS_DIR}" \
    --override-input fabrico11y "path:${FABRICO11Y_DIR}"
  nix build "path:.#checks.x86_64-linux.caddy-validate" \
    --override-input nomos "path:${NOMOS_DIR}" \
    --override-input fabrico11y "path:${FABRICO11Y_DIR}" \
    --no-link
  nix build "path:.#checks.x86_64-linux.vm-edge-e2e" \
    --override-input nomos "path:${NOMOS_DIR}" \
    --override-input fabrico11y "path:${FABRICO11Y_DIR}" \
    --no-link
  echo "      caddy-validate and vm-edge-e2e passed"
else
  echo "[4/9] Skipping VM check (--skip-vm)"
fi

echo "[5/9] Preparing ephemeral host flake wrapper..."
mkdir -p "$WRAPPER_DIR"
cp "$HOST_NIX_ABS" "${WRAPPER_DIR}/host.nix"
cat > "${WRAPPER_DIR}/flake.nix" <<FLAKE
{
  description = "Ephemeral deployment wrapper for ${HOST}";

  inputs = {
    site.url = "path:${REPO_ROOT}";
    nomos.url = "path:${NOMOS_DIR}";
    nixpkgs.follows = "nomos/nixpkgs";
    fabrico11y = {
      url = "path:${FABRICO11Y_DIR}";
      flake = false;
    };
  };

  outputs = { self, site, nomos, nixpkgs, fabrico11y }:
    let
      system = "x86_64-linux";
      pkgs = site.packages.\${system};
    in
    {
      nixosConfigurations.${HOST} = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          nomos.nixosModules.nomos-cell
          nomos.nixosModules.deadman-rollback
          site.nixosModules.mosoti-edge
          ./host.nix
          {
            services.mosotiEdge = {
              package = pkgs.mosoti-web;
              caddyPackage = pkgs.caddy-edge;
              nomosCellPackage = nomos.packages.\${system}.nomos-cell;
              canonPackage = pkgs.edge-canon;
              spindlePackage = pkgs.spindle;
            };
          }
        ];
      };
    };
}
FLAKE

if [ "$OFFLOAD" -eq 1 ]; then
  echo "[offload] Running nomos-ctl budget & build-closure pre-flight..."
  LEDGER_DB="${HOME}/.local/state/nomos/offload.sqlite3"
  nomos-ctl budget --db "$LEDGER_DB"
  DRV="$(nix path-info --derivation "path:${WRAPPER_DIR}#nixosConfigurations.${HOST}.config.system.build.toplevel" \
    --override-input site/nomos "path:${NOMOS_DIR}" \
    --override-input site/fabrico11y "path:${FABRICO11Y_DIR}")"
  nomos-ctl burst build-closure \
    --drv "$(basename "$DRV")" \
    --profile c3d-standard-16-lssd \
    --mins 60 \
    --job-id "mosoti-${HOST}-deploy" \
    --db "$LEDGER_DB"
fi

echo "[6/9] Building NixOS toplevel for ${HOST}..."
nix build "path:${WRAPPER_DIR}#nixosConfigurations.${HOST}.config.system.build.toplevel" \
  --override-input site/nomos "path:${NOMOS_DIR}" \
  --override-input site/fabrico11y "path:${FABRICO11Y_DIR}" \
  -o "$OUT_LINK"
TOPLEVEL="$(readlink -f "$OUT_LINK")"
echo "      TOPLEVEL=${TOPLEVEL}"

echo "[7/9] Verifying manifest.json inside built Nix closure..."
MOSOTI_PKG="$(nix path-info -r "$TOPLEVEL" | grep 'mosoti-web-[0-9]' | head -n 1)"
[ -n "$MOSOTI_PKG" ] || { echo "error: mosoti-web package not found in closure" >&2; exit 1; }
verify_manifest "${MOSOTI_PKG}/share/mosoti-web/static/manifest.json" "${MOSOTI_PKG}/share/mosoti-web/static"
echo "      store manifest verified in ${MOSOTI_PKG}"

echo "[8/9] Copying delta closure and switching ${HOST} via nomos-cell..."
nix copy --no-check-sigs --substitute-on-destination \
  --to "ssh://dev@${HOST}?compress=true&remote-program=/run/wrappers/bin/sudo%20/run/current-system/sw/bin/nix-store" \
  "$TOPLEVEL"
ssh "$HOST" "sudo nomos-cell nix-switch --toplevel '${TOPLEVEL}' --action switch"

echo "[9/9] Verifying live host state..."
CURRENT="$(ssh "$HOST" 'readlink -f /run/current-system')"
[ "$CURRENT" = "$TOPLEVEL" ] || rollback "active system mismatch: ${CURRENT} != ${TOPLEVEL}"

for unit in mosoti-web caddy spindle; do
  if ! ssh "$HOST" "systemctl is-active --quiet ${unit}"; then
    rollback "unit ${unit} is not active"
  fi
done

CANON="$(ssh "$HOST" 'systemctl cat nomos-cell.service | grep -oE "/nix/store/[^ ]+canon\.cbor" | head -n 1')"
if [ -n "$CANON" ]; then
  TRACE_OUT="$(ssh "$HOST" "sudo nomos-cell trace --canon '${CANON}'")"
  printf '%s\n' "$TRACE_OUT"
  printf '%s\n' "$TRACE_OUT" | grep -q '0 variance' || rollback "nomos-cell trace reported variance"
else
  echo "      warning: could not locate canon.cbor from nomos-cell.service"
fi

if [ -n "$SITE_URL" ]; then
  echo "[verify] Checking live HTTP endpoints at ${SITE_URL}..."
  mkdir -p "$LIVE_TMP"
  UA="Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"

  root_code="$(curl -sS -A "$UA" -o "${LIVE_TMP}/root.html" -w '%{http_code}' "${SITE_URL}/")"
  [ "$root_code" = "200" ] || rollback "GET / returned ${root_code}"
  grep -q '/static/init\.' "${LIVE_TMP}/root.html" || rollback "GET / missing /static/init."
  ! grep -q '/pkg/init\.js' "${LIVE_TMP}/root.html" || rollback "GET / references /pkg/init.js"

  moiric_code="$(curl -sS -A "$UA" -o "${LIVE_TMP}/moiric.html" -w '%{http_code}' "${SITE_URL}/moiric")"
  [ "$moiric_code" = "200" ] || rollback "GET /moiric returned ${moiric_code}"
  grep -q '/static/init\.' "${LIVE_TMP}/moiric.html" || rollback "GET /moiric missing /static/init."
  ! grep -q '/pkg/init\.js' "${LIVE_TMP}/moiric.html" || rollback "GET /moiric references /pkg/init.js"

  nf_code="$(curl -sS -A "$UA" -o "${LIVE_TMP}/404.html" -w '%{http_code}' "${SITE_URL}/no-such-page")"
  [ "$nf_code" = "404" ] || rollback "GET /no-such-page returned ${nf_code}"
  grep -q 'This page has drifted off' "${LIVE_TMP}/404.html" || rollback "GET /no-such-page missing friendly 404 text"

  for asset in $(grep -oE '/static/[A-Za-z0-9._-]+' "${LIVE_TMP}/root.html" "${LIVE_TMP}/moiric.html" | sed 's/^[^:]*://' | sort -u); do
    ac="$(curl -sS -A "$UA" -o /dev/null -w '%{http_code}' "${SITE_URL}${asset}")"
    [ "$ac" = "200" ] || rollback "GET ${asset} returned ${ac}"
  done

  for bot in ClaudeBot GPTBot; do
    bc="$(curl -sS -A "$bot" -o /dev/null -w '%{http_code}' "${SITE_URL}/")"
    [ "$bc" = "403" ] || rollback "bot UA ${bot} returned ${bc}, expected 403"
  done

  rc="$(curl -sS -A "$UA" -o /dev/null -w '%{http_code}' "${SITE_URL}/resume")"
  [ "$rc" = "404" ] || rollback "unsigned /resume returned ${rc}, expected 404"

  echo "      all HTTP, static, 404, bot, and resume checks passed"
fi

echo "DEPLOY_OK host=${HOST} prev=${PREV_SYSTEM} current=${TOPLEVEL}"
