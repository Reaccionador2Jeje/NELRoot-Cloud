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
```

The JSON status output includes operating system, architecture, logical CPU count, total memory when available, and agent version. It does not collect usernames, hostnames, IP addresses, or file contents.

## Registration protocol (planned)

The control plane will issue a one-time enrollment challenge. The node will establish a node-scoped identity, prove possession during enrollment, and receive a revocable short-lived credential. Heartbeats will be authenticated and replay-resistant. Credentials must never be stored in source control or printed in logs.

Registration and workload acceptance remain disabled until the API has durable storage, identity rotation/revocation, quotas, abuse controls, and security review.
