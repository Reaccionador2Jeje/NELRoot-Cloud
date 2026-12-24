#!/usr/bin/env bash
set -Eeuo pipefail

if [[ "${EUID}" -ne 0 ]]; then
  echo "Run this script with sudo or as root." >&2
  exit 1
fi
if [[ "$(dpkg --print-architecture)" != "amd64" && "$(dpkg --print-architecture)" != "arm64" ]]; then
  echo "Unsupported Debian architecture: $(dpkg --print-architecture)" >&2
  exit 1
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends \
  ca-certificates curl wget sudo openssh-server \
  incus incus-client qemu-system-x86 qemu-utils \
  wireguard-tools nftables jq

install -d -m 0755 /etc/sysctl.d
cat > /etc/sysctl.d/90-community-cloud-node.conf <<'EOF'
# Required for Incus bridge networking. Firewall policy is managed separately.
net.ipv4.ip_forward=1
net.ipv6.conf.all.forwarding=1
EOF
sysctl --system >/dev/null

systemctl enable --now ssh
if systemctl list-unit-files incus.service --no-legend 2>/dev/null | grep -q '^incus.service'; then
  systemctl enable --now incus.service
fi

install -d -m 0755 /usr/local/sbin
install -m 0755 "$(readlink -f "$0")" /usr/local/sbin/nelroot-cloud-node-bootstrap

echo
echo "Host prerequisites installed."
echo "Next: inspect storage and networking, then run 'sudo incus admin init' interactively."
echo "No public tenant execution, public firewall openings, or automatic node enrollment were enabled."
