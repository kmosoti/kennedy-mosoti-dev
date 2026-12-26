pub(crate) struct ScriptParams<'a> {
    pub(crate) host: &'a str,
    pub(crate) vm_name: &'a str,
    pub(crate) gcp_project: &'a str,
    pub(crate) bucket: &'a str,
    pub(crate) job_id: &'a str,
    pub(crate) base_key: &'a str,
    pub(crate) prebuilt_key: &'a str,
    pub(crate) signing_secret: &'a str,
    pub(crate) src_self: &'a str,
    pub(crate) src_nomos: &'a str,
    pub(crate) src_fabric: &'a str,
    pub(crate) src_nixpkgs: &'a str,
    pub(crate) skip_vm_test: bool,
}

pub(crate) fn render_startup_script(p: &ScriptParams<'_>) -> String {
    let shared_gcs = format!("gs://{}/staging/mosoti-shared", p.bucket);
    let stage_gcs = format!("gs://{}/staging/{}", p.bucket, p.job_id);
    let nix_gcs = format!("gs://{}/nix", p.bucket);
    let vm_step = if p.skip_vm_test {
        String::from(
            r#"echo "=== [6/6] Skipping vm-edge-e2e (--skip-vm-test) ==="
VM_TEST_STATUS="skipped-by-flag""#,
        )
    } else {
        String::from(
            r#"echo "=== [6/6] Building vm-edge-e2e driver and running E2E test ==="
VM_DRIVER=$(nix build -L --no-link --print-out-paths "$FLAKE#checks.x86_64-linux.vm-edge-e2e.driver")
echo "VM_DRIVER=$VM_DRIVER"
mkdir -p /mnt/nvme/vm-out
if [ -e /dev/kvm ]; then
  echo "Running vm-edge-e2e with KVM..."
  "$VM_DRIVER/bin/nixos-test-driver" -o /mnt/nvme/vm-out
  VM_TEST_STATUS="passed-kvm"
else
  echo "No /dev/kvm available; running under TCG emulation (timeout 480s)..."
  timeout 480 env QEMU_OPTS="-machine accel=tcg -smp 4" "$VM_DRIVER/bin/nixos-test-driver" -o /mnt/nvme/vm-out
  VM_TEST_STATUS="passed-tcg"
fi
echo "VM_TEST_STATUS=$VM_TEST_STATUS""#,
        )
    };

    format!(
        r#"#!/usr/bin/env bash
set -euo pipefail

export PATH="/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/snap/bin"
export HOME="/root"
export USER="root"
LOG="/var/log/mosoti-build.log"
SHARED_GCS="{shared_gcs}"
STAGE_GCS="{stage_gcs}"
STATUS_GCS="$STAGE_GCS/status.txt"
NIX_GCS="{nix_gcs}"
exec > >(tee -a "$LOG") 2>&1

BUILD_STATUS="FAILED"
VM_TEST_STATUS="not-run"
PREBUILT_HIT=0

cleanup_and_report() {{
  local rc=$?
  set +e
  if [ -f /dev/shm/nix-signing.key ]; then
    shred -u /dev/shm/nix-signing.key 2>/dev/null || rm -f /dev/shm/nix-signing.key
  fi
  echo "=== EXITING rc=$rc BUILD_STATUS=$BUILD_STATUS VM_TEST_STATUS=$VM_TEST_STATUS PREBUILT_HIT=$PREBUILT_HIT ==="
  gcloud storage cp "$LOG" "$STAGE_GCS/build.log" 2>/dev/null || true
  printf '%s\n' "$BUILD_STATUS" | gcloud storage cp - "$STATUS_GCS" 2>/dev/null || true
  sync
  sleep 2
  poweroff -f
}}
trap cleanup_and_report EXIT

echo "=== Starting {vm_name} at $(date -u +%Y-%m-%dT%H:%M:%SZ) ==="

NVME_DEV=""
if [ -e /dev/disk/by-id/google-local-nvme-ssd-0 ]; then
  NVME_DEV="/dev/disk/by-id/google-local-nvme-ssd-0"
else
  for dev in /dev/nvme*n1; do
    if [ -b "$dev" ] && ! lsblk -no MOUNTPOINT "$dev" | grep -q '/'; then
      NVME_DEV="$dev"
      break
    fi
  done
fi
mkdir -p /mnt/nvme
if [ -n "$NVME_DEV" ]; then
  mkfs.ext4 -F "$NVME_DEV"
  mount "$NVME_DEV" /mnt/nvme
fi
mkdir -p /mnt/nvme/nix /mnt/nvme/tmp /mnt/nvme/work/in-cache /mnt/nvme/work/src-cache /mnt/nvme/new-prebuilt /mnt/nvme/gcs-delta /nix
mount --bind /mnt/nvme/nix /nix
chmod 1777 /mnt/nvme/tmp
export TMPDIR=/mnt/nvme/tmp

export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq zstd xz-utils curl jq

echo "=== Installing Nix 2.28.3 (no channel add over IPv6) ==="
curl -fsSL https://releases.nixos.org/nix/nix-2.28.3/install -o /mnt/nvme/nix-install.sh
NIX_INSTALLER_NO_CHANNEL_ADD=1 sh /mnt/nvme/nix-install.sh --daemon --yes --no-channel-add

echo "=== Pulling staged sources and optional prebuilt cache ==="
gcloud storage cp "$SHARED_GCS/base-sources-{base_key}.tar" /mnt/nvme/base-sources.tar
tar -C /mnt/nvme/work/src-cache -xf /mnt/nvme/base-sources.tar
rm -f /mnt/nvme/base-sources.tar

gcloud storage cp "$STAGE_GCS/self-src.tar" /mnt/nvme/self-src.tar
tar -C /mnt/nvme/work/src-cache -xf /mnt/nvme/self-src.tar
rm -f /mnt/nvme/self-src.tar

if gcloud storage cp "$SHARED_GCS/prebuilt-{prebuilt_key}.tar" /mnt/nvme/prebuilt.tar 2>/dev/null; then
  tar -C /mnt/nvme/work/in-cache -xf /mnt/nvme/prebuilt.tar
  rm -f /mnt/nvme/prebuilt.tar
  PREBUILT_HIT=1
  echo "PREBUILT_HIT=1"
else
  echo "PREBUILT_HIT=0"
fi

cat > /etc/nix/nix.conf <<'EOF'
build-users-group = nixbld
experimental-features = nix-command flakes
max-jobs = auto
cores = 0
substituters = file:///mnt/nvme/work/in-cache https://cache.nixos.org/
trusted-public-keys = cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY=
require-sigs = false
EOF
systemctl restart nix-daemon
sleep 2
# shellcheck source=/dev/null
. /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh
export PATH="/nix/var/nix/profiles/default/bin:$PATH"

SRC_SELF="{src_self}"
SRC_NOMOS="{src_nomos}"
SRC_FABRIC="{src_fabric}"
SRC_NIXPKGS="{src_nixpkgs}"

nix copy --no-check-sigs --from file:///mnt/nvme/work/src-cache \
  "$SRC_SELF" "$SRC_NOMOS" "$SRC_FABRIC" "$SRC_NIXPKGS"

FLAKE="path:$SRC_SELF"

echo "=== [0/6] Fail-fast dry-run guard ==="
DRY_OUT=$(nix build --dry-run "$FLAKE#nixosConfigurations.{host}.config.system.build.toplevel" 2>&1)
echo "$DRY_OUT"
DRV_COUNT=$(printf '%s\n' "$DRY_OUT" | grep -cE '\.drv$' || true)
MAX_DRVS=350
if [ "$PREBUILT_HIT" -eq 0 ]; then
  MAX_DRVS=1500
fi
echo "DRV_COUNT=$DRV_COUNT MAX_DRVS=$MAX_DRVS PREBUILT_HIT=$PREBUILT_HIT"
if [ "$DRV_COUNT" -gt "$MAX_DRVS" ]; then
  echo "ERROR: Too many derivations to build ($DRV_COUNT > $MAX_DRVS); aborting"
  exit 1
fi
BUILD_DRVS=$(printf '%s\n' "$DRY_OUT" | grep -E '\.drv$' | grep -v -- '-env\.drv$' || true)
if printf '%s\n' "$BUILD_DRVS" | grep -qE 'bootstrap-stage0|-gcc-[0-9]|-perl-[0-9]|-glibc-[0-9]|-llvm-[0-9]'; then
  echo "ERROR: Unexpected base toolchain rebuild detected in dry-run; aborting"
  exit 1
fi

echo "=== [1/6] Building caddy-validate ==="
nix build -L --no-link "$FLAKE#checks.x86_64-linux.caddy-validate"

echo "=== [2/6] Building mosoti-web ==="
MOSOTI_WEB=$(nix build -L --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.mosoti-web")
echo "MOSOTI_WEB=$MOSOTI_WEB"

echo "=== [3/6] Verifying mosoti-web static manifest ==="
MANIFEST="$MOSOTI_WEB/share/mosoti-web/static/manifest.json"
cat "$MANIFEST"
echo ""
for key in init_js font_woff2 font_sans_woff2 wasm wasm_js; do
  val=$(jq -r --arg k "$key" '.[$k] // empty' "$MANIFEST")
  if [ -z "$val" ]; then
    echo "ERROR: manifest.json missing key $key"
    exit 1
  fi
  rel="${{val#/static/}}"
  if [ ! -f "$MOSOTI_WEB/share/mosoti-web/static/$rel" ]; then
    echo "ERROR: manifest file missing: $MOSOTI_WEB/share/mosoti-web/static/$rel"
    exit 1
  fi
done
if jq -e 'has("font_display_woff2")' "$MANIFEST" >/dev/null; then
  echo "ERROR: manifest.json must not contain font_display_woff2"
  exit 1
fi
grep -q '"/static/init\.' "$MANIFEST" || {{ echo "ERROR: manifest.json missing /static/init."; exit 1; }}
echo "Manifest verification PASSED"

echo "=== [4/6] Ensuring prebuilt packages (spindle, edge-canon, nomos-cell, caddy-edge, rust-wasm-toolchain, mosoti-cargo-vendor) ==="
nix build -L --no-link \
  "$FLAKE#packages.x86_64-linux.spindle" \
  "$FLAKE#packages.x86_64-linux.edge-canon" \
  "$FLAKE#packages.x86_64-linux.nomos-cell" \
  "$FLAKE#packages.x86_64-linux.caddy-edge" \
  "$FLAKE#packages.x86_64-linux.rust-wasm-toolchain" \
  "$FLAKE#packages.x86_64-linux.mosoti-cargo-vendor"
SPINDLE=$(nix build --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.spindle")
EDGE_CANON=$(nix build --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.edge-canon")
NOMOS_CELL=$(nix build --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.nomos-cell")
CADDY_EDGE=$(nix build --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.caddy-edge")
RUST_WASM=$(nix build --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.rust-wasm-toolchain")
CARGO_VENDOR=$(nix build --no-link --print-out-paths "$FLAKE#packages.x86_64-linux.mosoti-cargo-vendor")

echo "=== [5/6] Building {host} toplevel ==="
TOPLEVEL=$(nix build -L --no-link --print-out-paths "$FLAKE#nixosConfigurations.{host}.config.system.build.toplevel")
echo "TOPLEVEL=$TOPLEVEL"

{vm_step}

echo "=== Signing closure with {signing_secret} in tmpfs ==="
gcloud secrets versions access latest --secret={signing_secret} --project={gcp_project} > /dev/shm/nix-signing.key
chmod 0400 /dev/shm/nix-signing.key
nix store sign --key-file /dev/shm/nix-signing.key --recursive "$TOPLEVEL"
if [ "$PREBUILT_HIT" -eq 0 ]; then
  nix store sign --key-file /dev/shm/nix-signing.key "$RUST_WASM" "$CARGO_VENDOR"
fi
shred -u /dev/shm/nix-signing.key

if [ "$PREBUILT_HIT" -eq 0 ]; then
  echo "=== Publishing shared prebuilt cache prebuilt-{prebuilt_key}.tar ==="
  nix copy --to "file:///mnt/nvme/new-prebuilt?compression=zstd" \
    "$CADDY_EDGE" "$NOMOS_CELL" "$SPINDLE" "$EDGE_CANON" "$RUST_WASM" "$CARGO_VENDOR"
  tar -C /mnt/nvme/new-prebuilt -cf /mnt/nvme/prebuilt.tar .
  gcloud storage cp /mnt/nvme/prebuilt.tar "$SHARED_GCS/prebuilt-{prebuilt_key}.tar"
fi

echo "=== Exporting topological delta.nar.zst (excluding cache.nixos.org-1 paths) ==="
mapfile -t CLOSURE < <(nix-store -qR "$TOPLEVEL")
nix path-info --json "${{CLOSURE[@]}}" > /mnt/nvme/closure-info.json
jq -r '
  (if type == "array" then .[] else to_entries[] | (.value + {{path: .key}}) end)
  | select((.signatures // []) | any(startswith("cache.nixos.org-1:")))
  | .path
' /mnt/nvme/closure-info.json > /mnt/nvme/upstream-paths.txt
jq -r '
  (if type == "array" then .[] else to_entries[] | (.value + {{path: .key}}) end)
  | select(((.signatures // []) | any(startswith("cache.nixos.org-1:"))) | not)
  | .path
' /mnt/nvme/closure-info.json > /mnt/nvme/delta-set.txt
: > /mnt/nvme/delta-topo.txt
for p in "${{CLOSURE[@]}}"; do
  if grep -Fxq "$p" /mnt/nvme/delta-set.txt; then
    printf '%s\n' "$p" >> /mnt/nvme/delta-topo.txt
  fi
done
mapfile -t DELTA_PATHS < /mnt/nvme/delta-topo.txt
echo "CLOSURE_COUNT=${{#CLOSURE[@]}} UPSTREAM_COUNT=$(wc -l < /mnt/nvme/upstream-paths.txt) DELTA_COUNT=${{#DELTA_PATHS[@]}}"
nix-store --export "${{DELTA_PATHS[@]}}" | zstd -T0 -3 -o /mnt/nvme/delta.nar.zst
ls -lh /mnt/nvme/delta.nar.zst

echo "=== Uploading mosoti-web delta to $NIX_GCS ==="
nix copy --to "file:///mnt/nvme/gcs-delta?compression=xz" "$MOSOTI_WEB"
if [ -d /mnt/nvme/gcs-delta/nar ]; then
  gcloud storage cp --no-clobber /mnt/nvme/gcs-delta/nar/* "$NIX_GCS/nar/" || true
fi
if [ -f /mnt/nvme/gcs-delta/nix-cache-info ]; then
  gcloud storage cp --no-clobber /mnt/nvme/gcs-delta/nix-cache-info "$NIX_GCS/nix-cache-info" || true
fi
gcloud storage cp --no-clobber /mnt/nvme/gcs-delta/*.narinfo "$NIX_GCS/" || true

jq -n \
  --arg toplevel "$TOPLEVEL" \
  --arg mosoti_web "$MOSOTI_WEB" \
  --arg spindle "$SPINDLE" \
  --arg edge_canon "$EDGE_CANON" \
  --arg vm_test_status "$VM_TEST_STATUS" \
  --argjson prebuilt_hit "$PREBUILT_HIT" \
  --argjson closure_count "${{#CLOSURE[@]}}" \
  --argjson delta_count "${{#DELTA_PATHS[@]}}" \
  --argjson manifest "$(cat "$MANIFEST")" \
  '{{
    toplevel: $toplevel,
    mosoti_web: $mosoti_web,
    spindle: $spindle,
    edge_canon: $edge_canon,
    caddy_validate: "passed",
    vm_test_status: $vm_test_status,
    prebuilt_hit: ($prebuilt_hit == 1),
    closure_count: $closure_count,
    delta_count: $delta_count,
    manifest_json: $manifest
  }}' > /mnt/nvme/outputs.json

cat /mnt/nvme/outputs.json
gcloud storage cp /mnt/nvme/outputs.json "$STAGE_GCS/outputs.json"
gcloud storage cp /mnt/nvme/upstream-paths.txt "$STAGE_GCS/upstream-paths.txt"
gcloud storage cp /mnt/nvme/delta.nar.zst "$STAGE_GCS/delta.nar.zst"

BUILD_STATUS="DONE"
echo "=== Build and upload completed cleanly ==="
"#,
        shared_gcs = shared_gcs,
        stage_gcs = stage_gcs,
        nix_gcs = nix_gcs,
        vm_name = p.vm_name,
        host = p.host,
        base_key = p.base_key,
        prebuilt_key = p.prebuilt_key,
        signing_secret = p.signing_secret,
        gcp_project = p.gcp_project,
        src_self = p.src_self,
        src_nomos = p.src_nomos,
        src_fabric = p.src_fabric,
        src_nixpkgs = p.src_nixpkgs,
        vm_step = vm_step,
    )
}
