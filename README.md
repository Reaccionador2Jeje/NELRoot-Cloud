# NELRoot Cloud

Community-powered Linux shell infrastructure.

**Version:** 0.1.0 · **Status:** Early development

NELRoot Cloud coordinates Linux shell requests across community-operated compute nodes. The control plane does not execute user workloads: Linux environments run on provider machines.

## Goals

- Public API and developer CLI.
- Community-operated Linux nodes (x86_64 and AArch64).
- Remote interactive shells.
- Persistent workspaces with explicit synchronization state.
- Free access with fair-use limits.
- Open-source implementation.

## Current implementation

- `nelroot-cloud-core`: shared domain types, shell lifecycle, resource limits, and request validation.
- `nelroot-cloud-node`: read-only provider capability detection, configuration validation, and local preflight CLI.
- `apps/api`: Cloudflare Workers health endpoint and explicit fail-closed responses for shell and node operations.
- `docs/`: architecture, security, API, and provider documentation.
- GitHub Actions: formatting, workspace tests, and Clippy.

### Run the node preflight

Requires stable Rust.

```sh
cargo run -p nelroot-cloud-node -- check
cargo run -p nelroot-cloud-node -- status
```

The status command reports operating system, architecture, logical CPU count, total memory when available, and agent version. It does not register the machine or accept workloads.

### Validate the workspace

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Important limitations

**Remote shell execution and community node enrollment are not enabled yet.** The current node agent is preflight-only. Public execution is blocked until durable node identity, authentication, tenant isolation, resource enforcement, storage, and security tests are implemented and reviewed.

Community nodes are untrusted infrastructure. Rootless execution alone is not proof of isolation. Never expose a provider node to public tenants until the requirements in [docs/SECURITY.md](docs/SECURITY.md) are met.

## License

Apache-2.0.
