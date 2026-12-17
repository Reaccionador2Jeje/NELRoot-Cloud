# Security requirements

Both providers and users are untrusted. Public multi-tenant execution is a release blocker until all requirements below are implemented and tested.

- Tested isolation boundary between tenant workload and provider host.
- Enforced CPU, memory, process, disk, and network limits.
- No host root, host socket, or unrestricted host filesystem access for tenants.
- Per-node identity, short-lived credentials, rotation, and revocation.
- Authenticated, integrity-protected control and terminal channels.
- Server-side workspace ownership checks.
- Image digest verification and signed release metadata.
- Audit events and abuse controls.
- Provider opt-in, quotas, and immediate opt-out.
- Adversarial cross-tenant and host-boundary tests.

Rootless execution alone is not proof of isolation. Do not expose community nodes to public tenants until the isolation backend passes review.
