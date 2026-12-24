# Colosal Linux

Colosal Linux is the Debian 13-based operating-system distribution for personal and community Linux cloud nodes. Its **Colossal Sleep** mechanism drains a node and hands workloads to other healthy nodes before the local computer suspends. A sleeping computer cannot execute VPS workloads itself.

See [Colosal Linux architecture and sleep design](../docs/COLOSAL_LINUX.md) for its lifecycle, safety rules, personal/community modes, and visual direction.

---

This directory contains the first installable operating-system layer for the community cloud. It is built on Debian 13 (trixie) and distributed as a Debian Installer network-boot bundle, not as a custom kernel or a prebuilt ISO.

## What this milestone provides

- A reproducible amd64 PXE bundle based on the official Debian Installer netboot archive.
- A preseed profile for locale, networking, SSH, and cloud-node packages.
- An idempotent post-install bootstrap for Incus, KVM/QEMU, WireGuard tools, nftables, and host networking prerequisites.
- A node preflight that reports whether the machine can host containers and/or KVM guests.
- A documented safe boundary: installing the OS does not enroll the node, expose it to the public internet, or permit tenant workloads.

## Build the PXE bundle

Run on Debian/Ubuntu with `curl`, `tar`, `gzip`, `find`, and `sha256sum` installed:

```sh
bash os/netboot/build.sh http://192.168.1.10/preseed.cfg
```

Replace the example address with an HTTP URL reachable by machines booting the installer. The output is written to `dist/netboot/`. Copy its contents to a TFTP root and serve `preseed.cfg` over HTTP. Configure DHCP/PXE to point clients at the TFTP bootloader supplied by Debian's archive.

The builder uses HTTPS to download the official Debian 13 netboot archive. It records a SHA-256 digest for the downloaded archive so the local artifact can be checked later. This digest is not an independent Debian signature verification.

## Install

1. Back up the target computer. The Debian Installer will ask you to choose a disk and partitioning method; do not proceed unless you have selected the correct disk.
2. Boot through PXE using the generated bundle.
3. Set up the administrator account when prompted.
4. Finish installation and reboot.
5. Log in locally or over SSH, then run:

```sh
sudo /usr/local/sbin/nelroot-cloud-node-bootstrap
sudo /usr/local/sbin/nelroot-cloud-node-verify
```

6. Review the Incus storage/network setup before running `sudo incus admin init`.

## Current scope

This is a real Debian Installer profile and node bootstrap, not yet a finished public cloud. The existing Cloud control plane supports signed node enrollment and authenticated heartbeats. Public tenant execution remains deliberately disabled until isolation, quotas, credential revocation, storage lifecycle, abuse controls, and security tests are complete.

See [NETBOOT.md](../docs/NETBOOT.md), [NODE_SECURITY.md](../docs/NODE_SECURITY.md), and [PROVIDERS.md](../docs/PROVIDERS.md).
