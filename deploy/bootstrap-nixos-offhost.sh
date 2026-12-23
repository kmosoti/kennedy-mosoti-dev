#!/usr/bin/env sh
set -eu

# Off-host NixOS 26.11 converter for 458 MiB DigitalOcean droplets.
# Builds closure on the operator host (or plans Spot offload via --offload), streams
# directly to /nix/store on disk with a 2 GiB swapfile (zero tmpfs kexec),
# preserves Tailscale state and SSH host keys via /etc/NIXOS_LUSTRATE, and
# verifies /boot/grub/grub.cfg BEFORE rebooting.

HOST="${1:-edge-example}"
NOMOS_DIR="${NOMOS_DIR:-../MoiricDev/Nomos}"
FABRICO11Y_DIR="${FABRICO11Y_DIR:-../MoiricDev/FabricO11y}"
OFFLOAD=0
if [ "${2:-}" = "--offload" ]; then
  OFFLOAD=1
fi

echo "[1/5] Building NixOS closure for $HOST..."
OUT_LINK="/data/tmp/${HOST}-toplevel"
nix build "path:.#nixosConfigurations.${HOST}.config.system.build.toplevel" \
  --override-input nomos "path:${NOMOS_DIR}" \
  --override-input fabrico11y "path:${FABRICO11Y_DIR}" \
  -o "$OUT_LINK"
TOPLEVEL=$(readlink -f "$OUT_LINK")
echo "      toplevel=$TOPLEVEL"

if [ "$OFFLOAD" -eq 1 ]; then
  echo "[offload] Planning Spot closure build via nomos-ctl..."
  DRV=$(nix path-info --derivation "$TOPLEVEL")
  DRV_BASE=$(basename "$DRV")
  nomos-ctl burst build-closure \
    --drv "$DRV_BASE" \
    --profile c3d-standard-16-lssd \
    --mins 60 \
    --job-id "mosoti-${HOST}-closure" \
    --db "$HOME/.local/state/nomos/offload.sqlite3"
fi

echo "[2/5] Preparing swapfile + single-user Nix on $HOST..."
ssh "$HOST" 'sh -eu -s' <<'EOF'
if ! swapon --show | grep -q /swapfile; then
  sudo fallocate -l 2G /swapfile
  sudo chmod 600 /swapfile
  sudo mkswap /swapfile
  sudo swapon /swapfile
fi
if [ ! -x /nix/var/nix/profiles/default/bin/nix-store ] && [ ! -x "$HOME/.nix-profile/bin/nix-store" ]; then
  curl -fsSL https://nixos.org/nix/install | sh -s -- --no-daemon
fi
mkdir -p "$HOME/.config/nix"
printf 'max-jobs = 1\ncores = 1\n' > "$HOME/.config/nix/nix.conf"
EOF

echo "[3/5] Copying pre-built closure onto disk on $HOST (substituting upstream from cache.nixos.org)..."
nix copy --no-check-sigs --substitute-on-destination \
  --to "ssh://dev@${HOST}?remote-program=/home/dev/.nix-profile/bin/nix-store&compress=true" \
  "$TOPLEVEL"
echo "      closure copied successfully"

echo "[4/5] Staging secrets, NIXOS_LUSTRATE, profile, and GRUB..."
ssh "$HOST" "TOPLEVEL='$TOPLEVEL' sh -eu -s" <<'EOF'
test -d "$TOPLEVEL"
sudo mkdir -p /etc/nomos/secrets /var/lib/mosoti-web
sudo chmod 0750 /etc/nomos/secrets /var/lib/mosoti-web
if [ ! -s /etc/nomos/secrets/resume-hmac.key ]; then
  sudo sh -c 'umask 077 && head -c 32 /dev/urandom | od -An -tx1 | tr -d " \n" > /etc/nomos/secrets/resume-hmac.key'
  sudo chmod 0400 /etc/nomos/secrets/resume-hmac.key
fi
sudo touch /etc/NIXOS
sudo tee /etc/NIXOS_LUSTRATE >/dev/null <<'LUSTRATE'
etc/ssh/ssh_host_ecdsa_key
etc/ssh/ssh_host_ecdsa_key.pub
etc/ssh/ssh_host_ed25519_key
etc/ssh/ssh_host_ed25519_key.pub
etc/ssh/ssh_host_rsa_key
etc/ssh/ssh_host_rsa_key.pub
var/lib/tailscale
var/lib/caddy
etc/nomos/secrets
var/lib/mosoti-web
swapfile
LUSTRATE

sudo mkdir -p /nix/var/nix/profiles
sudo ln -sfn "$TOPLEVEL" /nix/var/nix/profiles/system-1-link
sudo ln -sfn system-1-link /nix/var/nix/profiles/system
sudo "$TOPLEVEL/bin/switch-to-configuration" boot
sudo grep -q "$TOPLEVEL" /boot/grub/grub.cfg
echo "      GRUB verified with $TOPLEVEL"
EOF

echo "[5/5] Ready. Reboot $HOST when approved: ssh $HOST sudo reboot"
