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

The identity command creates an Ed25519 keypair locally under the user's configuration directory. On Unix, the configuration directory is created with owner-only permissions and the identity file uses mode `0600`. The private key is never printed; only the public key is shown. Existing identity files are never overwritten. Back up the identity file securely: losing it means the node must be enrolled again with a new identity.

The JSON status output includes operating system, architecture, logical CPU count, total memory when available, and agent version. It does not collect usernames, hostnames, IP addresses, or file contents.

## Enrollment status

Local identity generation is groundwork only. The agent does not yet send keys to the API, register a node, send heartbeats, or accept workloads. The API remains fail-closed until durable identity storage, one-time enrollment challenges, credential rotation/revocation, quotas, and abuse controls are implemented.

## Registration protocol (planned)

The control plane will issue a one-time enrollment challenge. The node will prove possession of its private key by signing that challenge, then receive a node-scoped revocable credential. Heartbeats will be authenticated and replay-resistant. Credentials must never be stored in source control or printed in logs.
