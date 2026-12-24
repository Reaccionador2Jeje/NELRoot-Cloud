# Community node security boundaries

Community nodes are operated by independent people and must be treated as untrusted infrastructure. A successful enrollment proves control of a node identity; it does not prove that the host is safe for arbitrary tenants.

## Current allowed operations

- Hardware and operating-system preflight.
- Local Incus installation and operator-controlled initialization.
- Signed node enrollment and authenticated heartbeat through the existing control-plane API, after its database and Worker are configured.
- Reporting node capacity and availability.

## Explicitly not enabled

- Public tenant shell execution.
- Arbitrary command execution received from the control plane.
- Cross-provider shared storage.
- Automatic host firewall changes or router port forwarding.
- Automatic placement of workloads on an untrusted node.
- Claims that a rootless container is a complete security boundary.

## Required before public workloads

1. A threat model for malicious tenants and malicious providers.
2. Strong isolation review (prefer disposable VMs for mutually untrusted tenants; containers alone are not an adequate boundary for every threat model).
3. Per-instance CPU, memory, disk I/O, process-count, and network quotas enforced by the host.
4. Authenticated, short-lived workload credentials with rotation and revocation.
5. Provider consent and explicit workload placement policy.
6. Encrypted transport between nodes and the control plane.
7. Storage ownership, encryption, deletion, backup, and migration semantics.
8. Abuse reporting, rate limits, audit logs, and emergency node quarantine.
9. Security tests and independent review before enabling tenant execution.

## Operator guidance

- Do not expose the Incus API socket to the internet.
- Do not place untrusted users in the `incus-admin` group; it grants host-level control.
- Do not run the node agent as root unless a narrowly scoped, reviewed privileged helper is introduced.
- Do not publish a provider node's SSH or management ports without firewall and key-management review.
- Keep backups of provider data and test restoration.
- Treat provider-supplied images and workloads as untrusted input.

The OS bootstrap intentionally installs prerequisites only. It does not open public ports, create a public admin account, initialize storage, or enable tenant execution.
