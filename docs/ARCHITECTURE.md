# Architecture

NELRoot Cloud separates its control plane from its compute plane.

- **Control plane:** Cloudflare Workers API, authentication, desired state, scheduler coordination.
- **Metadata:** Neon PostgreSQL stores accounts, nodes, shells, and lifecycle events.
- **Compute plane:** community-operated Linux machines run NELRoot Node and a supported isolation backend.
- **Object storage:** Tigris stores immutable images and durable workspace snapshots.

A shell request is asynchronous: queued -> provisioning -> running -> suspended. Provider loss moves a shell to interrupted; it does not imply live migration. A workspace is marked persistent only after a verified durable snapshot.

The initial milestone implements shared domain types and validation. Public execution remains disabled until isolation, identity, quotas, and security tests are complete.
