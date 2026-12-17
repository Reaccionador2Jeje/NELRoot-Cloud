# Community provider nodes

## Provider principles

- Participation is voluntary and providers can opt out at any time.
- The agent reports capabilities; it does not grant users host access.
- No workload is accepted by the initial preflight-only agent.
- Provider capacity must be explicitly capped by its owner.
- Node identity must be revocable and scoped to one node.
- Public workloads require a reviewed isolation backend.

## Current node-agent milestone

The `nelroot-cloud-node` crate provides read-only capability detection, provider configuration validation, and a local preflight CLI:

```sh
cargo run -p nelroot-cloud-node -- check
cargo run -p nelroot-cloud-node -- status
cargo run -p nelroot-cloud-node -- identity
```

The identity command creates an Ed25519 keypair locally under the user's configuration directory. On Unix, the configuration directory is created with owner-only permissions and the identity file uses mode `0600`. The private key is never printed; only the public key is shown. Existing identity files are never overwritten.

## Control-plane enrollment milestone

The Worker API now contains a Neon-backed enrollment protocol:

- one-time, five-minute Ed25519 challenges;
- signature verification against the node's public key;
- atomic challenge consumption and node creation;
- random node-scoped bearer token returned once, with only its SHA-256 hash stored;
- authenticated heartbeat endpoint and offline-by-default registration.

Apply `apps/api/migrations/0001_provider_nodes.sql` to the Neon database and configure `DATABASE_URL` as a Worker secret before using these routes. See [API v1](API.md).

The Rust agent has not yet been wired to call these routes. Registration is not proof of isolation and does not enable workload execution.

## Security gate

Public workloads remain disabled until the isolation backend, resource limits, credential rotation/revocation, abuse controls, audit trail, and adversarial tests are implemented and reviewed. Rootless execution alone is not proof of isolation.
