# NELRoot Cloud

Community-powered Linux shell infrastructure.

**Version:** 1.0.0 · **Status:** Early development

NELRoot Cloud coordinates Linux shell requests across community-operated compute nodes. The control plane does not execute user workloads: Linux environments run on provider machines.

## Goals

- Public API and developer CLI.
- Community-operated Linux nodes (x86_64 and AArch64).
- Remote interactive shells.
- Persistent workspaces with explicit synchronization state.
- Free access with fair-use limits.
- Open-source implementation.

## Current implementation

The repository contains the shared Rust domain model, request validation, lifecycle types, architecture/security/API documentation, and a workspace test suite.

**Remote shell execution is not enabled yet.** Public execution is blocked until node identity, tenant isolation, resource enforcement, and security tests are implemented and reviewed.

## Layout

- `crates/cloud-core`: shared domain types and validation.
- `apps/api`: planned Cloudflare Workers control plane.
- `docs/`: architecture, security, and API contracts.

## Development

Requires stable Rust.

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Security

Community nodes are untrusted infrastructure. Rootless execution alone is not proof of isolation. Never expose a provider node to public tenants until the requirements in [docs/SECURITY.md](docs/SECURITY.md) are met.

## License

Apache-2.0.
