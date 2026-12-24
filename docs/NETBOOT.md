# Debian cloud-node netboot

The first operating-system delivery is a Debian 13 (trixie) amd64 network-boot bundle. It uses the official Debian Installer kernel/initrd and adds a PXE menu plus a preseed profile.

## Build

```sh
sudo apt-get install curl tar gzip coreutils findutils
git clone https://github.com/Reaccionador2Jeje/NELRoot-Cloud.git
cd NELRoot-Cloud
bash os/netboot/build.sh http://192.168.1.10/preseed.cfg
```

Replace the sample URL with the address of an HTTP server reachable from the installer. The output directory is `dist/netboot/`.

The builder downloads the official archive over HTTPS and records its SHA-256 digest. The digest is for local artifact integrity; the current script does not independently verify a Debian archive signature.

## PXE serving

- Copy the contents of `dist/netboot/` to the TFTP root used by your PXE service.
- Serve `dist/netboot/preseed.cfg` from the exact URL passed to the builder.
- Configure DHCP option 66/67 or your router's equivalent to point clients at the Debian PXE loader from the extracted archive.
- For UEFI clients, use the GRUB configuration under `grub/grub.cfg`; for legacy BIOS PXE, use `pxelinux.cfg/default`.

The repository does not configure your router, DHCP, TFTP, or firewall. Do not expose TFTP or the installer to the public internet.

## Installer behavior

The profile sets Spanish (Chile), Latin American keyboard, America/Santiago time, SSH, Incus, QEMU/KVM tools, WireGuard tools, nftables, and basic administration utilities.

Disk selection, partitioning, and administrator credentials remain interactive. This is intentional: a netboot installation must not silently erase a machine's existing disk.

## After installation

```sh
sudo /usr/local/sbin/nelroot-cloud-node-bootstrap
sudo /usr/local/sbin/nelroot-cloud-node-verify
sudo incus admin init
```

Review the storage pool and bridge settings before confirming Incus initialization. For an old laptop with a single disk and limited memory, start with the default directory-backed storage and lightweight containers. Do not run several virtual machines on a 4 GB host.

## ThinkPad Edge E430 notes

The E430's first role is a development/test node. It can host small Linux containers when powered on, but it is not a highly available cloud server. The community control plane must continue independently when this node is offline. Any workload placed on this node is unavailable while it is powered off unless the application data and workload are migrated or replicated to another node.
