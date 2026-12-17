# Architecture

NELRoot Cloud is a distributed service. No user-owned workstation or phone is part of the production dependency chain.

## Control plane (managed cloud)

- Cloudflare Workers: stateless HTTPS API and coordination endpoints.
- Neon PostgreSQL: provider registry, enrollment, verification state, resource reports, and scheduling metadata.
- Cloudflare Pages: static dashboard and documentation only.
- Tigris: immutable Linux image objects and verified workspace snapshots.
- GitHub Actions: build and release automation; never a runtime host.

These services are independent of provider machines. If a provider tower goes offline, the control plane remains available and marks that capacity unavailable after its heartbeat lease expires. Managed-service free tiers are quota-limited; zero cost is a design target, not an unlimited-availability promise.

## Compute plane: provider-operated towers

Two provider classes share one Node Agent protocol:

- **Community:** universities, labs, nonprofits, open-source groups, and volunteer compute groups. Enrollment is self-declared and does not imply identity verification or workload trust.
- **Professional:** hosting operators and data centers. Enrollment is tagged professional and starts as pending_review. A provider must be reviewed before any future production eligibility. A client cannot self-approve verification.

Each tower runs NELRoot Node Agent as a service managed by its operator (systemd, OpenRC, or equivalent). The agent reports health and capabilities over outbound HTTPS; the control plane does not need inbound access to a tower. Provider machines must be dedicated or explicitly partitioned, patched, monitored, and operated by the provider. The project maintainer's personal PC is never a required node.

## Scheduling model

The scheduler selects only eligible nodes with a fresh heartbeat, matching CPU architecture, available advertised capacity, compatible runtime/isolation capabilities, and policy approval. It must reserve capacity atomically in the database before dispatch. Provider class is a policy attribute, not proof that a community node is unsafe or a professional node is safe.

A node heartbeat lease expires after missed intervals; expired nodes are excluded from new placements. Workloads on a lost node become interrupted until recovery or restore from a verified snapshot. There is no implied live migration.

## Runtime and security boundary

NELRoot Runtime runs on provider towers behind a reviewed isolation backend. Rootless alone is not a tenant boundary. Public execution stays disabled until namespaces, seccomp, cgroups/resource limits, filesystem isolation, network policy, lifecycle cleanup, audit, and adversarial escape testing have been reviewed.

A shell request is asynchronous: queued -> provisioning -> running -> suspended. A workspace is persistent only after a verified durable snapshot.