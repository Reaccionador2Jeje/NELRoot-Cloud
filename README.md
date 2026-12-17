# NELRoot Cloud

Community-powered Linux shell infrastructure.

**Version:** 0.1.0 · **Status:** Early development

NELRoot Cloud coordinates Linux shell infrastructure across independently operated community and professional provider towers. The control plane runs on managed cloud services and never depends on the maintainer's personal PC or phone. Linux runtimes are hosted by provider-operated machines.

## Goals

- Public API and developer CLI.
- Community-operated Linux nodes (x86_64 and AArch64).
- Remote interactive shells.
- Persistent workspaces with explicit synchronization state.
- Free access with fair-use limits.
- Open-source implementation.

## Current implementation

- `nelroot-cloud-core`: shared domain types, shell lifecycle, resource limits, and request validation.
- `nelroot-cloud-node`: provider capability detection, local Ed25519 identity, signed enrollment, secure node-token storage, and one-shot authenticated heartbeats.
- `apps/api`: Cloudflare Worker with health reporting, Neon-backed signed node-enrollment challenge/registration endpoints, and authenticated node heartbeats.
- `apps/api/migrations`: PostgreSQL schema for provider enrollment and node records.
- `docs/`: architecture, security, API, provider, and infrastructure cost documentation.
- GitHub Actions: Rust formatting, workspace tests, Clippy, and Worker API type-checking.

### Run the node preflight

Requires stable Rust.

```sh
cargo run -p nelroot-cloud-node -- check
cargo run -p nelroot-cloud-node -- status
cargo run -p nelroot-cloud-node -- identity
cargo run -p nelroot-cloud-node -- enroll --url https://YOUR-WORKER.workers.dev --name my-node
cargo run -p nelroot-cloud-node -- heartbeat
```

The status command reports operating system, architecture, logical CPU count, total memory when available, and agent version. The identity command creates a local Ed25519 identity. Enrollment signs a short-lived server challenge and stores the returned node credential in an owner-only file; heartbeat sends one authenticated status update. Keep both local credential files secret.

### Validate the workspace

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

### Prepare the provider API

The API enrollment routes are implemented but require setup before they can be used:

1. Apply `apps/api/migrations/0001_provider_nodes.sql` and `0002_provider_federation.sql` to the Neon database, in order.
2. Set `DATABASE_URL` as a secret for the Cloudflare Worker.
3. Deploy the Worker and configure Cloudflare rate limiting for enrollment routes.

The Rust node agent can enroll and send one heartbeat after these endpoints are deployed. See [docs/API.md](docs/API.md) and [docs/PROVIDERS.md](docs/PROVIDERS.md).

## Infrastructure cost policy

The baseline architecture targets **US$0/month** by staying within Cloudflare Workers Free and static Pages hosting, while using Neon and Tigris under their own free-tier limits. Cloudflare Containers and Workers Paid are explicitly excluded. Read [docs/COSTS.md](docs/COSTS.md) before adding or enabling any infrastructure service.

Free tiers have quotas and may change; US$0 is a design target, not a guarantee of unlimited service or availability.

## Important limitations

**Remote shell execution, terminal connections, and public workload scheduling are not enabled.** Node enrollment is only the first control-plane milestone; registration does not grant permission to execute user workloads. The node agent remains preflight-only.

Public execution is blocked until tenant isolation, resource enforcement, credential rotation/revocation, storage, abuse controls, and security tests are implemented and reviewed.

Community nodes are untrusted infrastructure. Rootless execution alone is not proof of isolation. Never expose a provider node to public tenants until the requirements in [docs/SECURITY.md](docs/SECURITY.md) are met.

## License

Apache-2.0.
