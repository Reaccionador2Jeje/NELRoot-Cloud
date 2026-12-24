#!/usr/bin/env bash
set -u

failures=0
warnings=0
ok() { printf '[ OK ] %s\n' "$1"; }
warn() { printf '[WARN] %s\n' "$1"; warnings=$((warnings + 1)); }
fail() { printf '[FAIL] %s\n' "$1"; failures=$((failures + 1)); }

printf 'Community cloud node preflight\n'
printf 'Architecture: %s\n' "$(uname -m)"
printf 'Kernel: %s\n' "$(uname -r)"
printf 'Logical CPUs: %s\n' "$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo unknown)"
if [[ -r /proc/meminfo ]]; then
  awk '/MemTotal/ { printf "Memory: %.1f GiB\n", $2/1024/1024 }' /proc/meminfo
fi

if command -v incus >/dev/null 2>&1; then
  ok "Incus client installed"
  if incus info >/dev/null 2>&1; then
    ok "Incus daemon responds"
  else
    warn "Incus is installed but not initialized or the current user lacks permission"
  fi
else
  fail "Incus is not installed"
fi

if [[ -c /dev/kvm ]]; then
  ok "/dev/kvm exists; hardware-assisted virtualization is exposed"
else
  warn "/dev/kvm is unavailable; use containers or check BIOS virtualization settings"
fi

if command -v nft >/dev/null 2>&1; then
  ok "nftables is installed"
else
  warn "nftables is missing"
fi
if command -v wg >/dev/null 2>&1; then
  ok "WireGuard tools are installed"
else
  warn "WireGuard tools are missing"
fi
if systemctl is-active --quiet ssh; then
  ok "SSH service is active"
else
  warn "SSH service is not active"
fi

printf '\nSummary: %s failure(s), %s warning(s)\n' "$failures" "$warnings"
if (( failures > 0 )); then exit 1; fi
exit 0
