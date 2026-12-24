#!/usr/bin/env bash
set -Eeuo pipefail

CODENAME="${DEBIAN_CODENAME:-trixie}"
ARCH="${DEBIAN_ARCH:-amd64}"
PRESEED_URL="${1:-}"
ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
OUTPUT_DIR="${OUTPUT_DIR:-$ROOT_DIR/dist/netboot}"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

if [[ -z "$PRESEED_URL" ]]; then
  echo "Usage: bash $0 https://host.example/preseed.cfg" >&2
  exit 2
fi
case "$PRESEED_URL" in
  https://*|http://*) ;;
  *) echo "PRESEED_URL must be an http:// or https:// URL" >&2; exit 2 ;;
esac
if [[ "$ARCH" != "amd64" ]]; then
  echo "Only amd64 is supported by this initial netboot profile (DEBIAN_ARCH=$ARCH)." >&2
  exit 2
fi
for cmd in curl tar find sha256sum install sed; do
  command -v "$cmd" >/dev/null 2>&1 || { echo "Missing required command: $cmd" >&2; exit 1; }
done

BASE_URL="${PRESEED_URL%/*}"
if [[ "$BASE_URL" == "$PRESEED_URL" ]]; then
  echo "PRESEED_URL must include a filename, normally /preseed.cfg" >&2
  exit 2
fi
if [[ "$BASE_URL" == *'|'* || "$BASE_URL" == *'&'* ]]; then
  echo "The preseed URL path cannot contain | or & characters." >&2
  exit 2
fi

BASE_URL="https://deb.debian.org/debian/dists/$CODENAME/main/installer-$ARCH/current/images/netboot"
ARCHIVE="$WORK_DIR/netboot.tar.gz"
echo "Downloading Debian $CODENAME $ARCH netboot archive..."
curl --fail --location --retry 3 --retry-delay 2 --output "$ARCHIVE" "$BASE_URL/netboot.tar.gz"
sha256sum "$ARCHIVE" > "$WORK_DIR/netboot.tar.gz.sha256"

mkdir -p "$WORK_DIR/unpacked" "$OUTPUT_DIR"
tar -xzf "$ARCHIVE" -C "$WORK_DIR/unpacked"
LINUX_PATH="$(find "$WORK_DIR/unpacked" -type f -path '*/debian-installer/amd64/linux' -print -quit)"
INITRD_PATH="$(find "$WORK_DIR/unpacked" -type f -path '*/debian-installer/amd64/initrd.gz' -print -quit)"
if [[ -z "$LINUX_PATH" || -z "$INITRD_PATH" ]]; then
  echo "Debian netboot archive layout was not recognized; refusing to produce an incomplete bundle." >&2
  exit 1
fi

cp -a "$WORK_DIR/unpacked/." "$OUTPUT_DIR/"
mkdir -p "$OUTPUT_DIR/pxelinux.cfg" "$OUTPUT_DIR/grub"
install -m 0644 "$ROOT_DIR/os/node/bootstrap.sh" "$OUTPUT_DIR/bootstrap.sh"
install -m 0644 "$ROOT_DIR/os/node/verify.sh" "$OUTPUT_DIR/verify.sh"
install -m 0644 "$WORK_DIR/netboot.tar.gz.sha256" "$OUTPUT_DIR/SOURCE-SHA256SUM"
printf '%s\n' "Debian $CODENAME $ARCH netboot archive" > "$OUTPUT_DIR/SOURCE.txt"
printf 'Preseed URL: %s\n' "$PRESEED_URL" >> "$OUTPUT_DIR/SOURCE.txt"

sed \
  -e "s|__BOOTSTRAP_URL__|$BASE_URL/bootstrap.sh|g" \
  -e "s|__VERIFY_URL__|$BASE_URL/verify.sh|g" \
  "$ROOT_DIR/os/netboot/preseed.cfg" > "$OUTPUT_DIR/preseed.cfg"

REL_LINUX="${LINUX_PATH#"$WORK_DIR/unpacked/"}"
REL_INITRD="${INITRD_PATH#"$WORK_DIR/unpacked/"}"
cat > "$OUTPUT_DIR/pxelinux.cfg/default" <<EOF
DEFAULT cloud-node
PROMPT 0
TIMEOUT 50
LABEL cloud-node
  KERNEL /$REL_LINUX
  APPEND initrd=/$REL_INITRD auto=true priority=critical interface=auto netcfg/choose_interface=auto preseed/url=$PRESEED_URL ---
EOF

cat > "$OUTPUT_DIR/grub/grub.cfg" <<EOF
set default=0
set timeout=5
menuentry 'Install Debian community cloud node' {
    linux /$REL_LINUX auto=true priority=critical interface=auto netcfg/choose_interface=auto preseed/url=$PRESEED_URL ---
    initrd /$REL_INITRD
}
EOF

echo "Netboot bundle created at: $OUTPUT_DIR"
echo "Serve every file in this directory over HTTP and copy the Debian PXE tree to TFTP."
echo "Preseed downloads bootstrap.sh and verify.sh from: $BASE_URL"
echo "This bundle does not configure DHCP/TFTP or partition disks automatically."
