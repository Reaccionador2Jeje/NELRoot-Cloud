# Community provider nodes

## Provider principles

- Participation is voluntary and providers can opt out at any time.
- The agent reports capabilities; it does not grant users host access.
- No workload is accepted by the current agent.
- Provider capacity must be explicitly capped by its owner.
- Node identity is cryptographic and scoped to one node.
- Public workloads require a reviewed isolation backend.

## Install and prepare the agent

Build from the repository with stable Rust:

```sh
cargo build --release -p nelroot-cloud-node
./target/release/nelroot-cloud-node check
./target/release/nelroot-cloud-node identity
```

The identity command creates an Ed25519 keypair under `~/.config/nelroot-cloud/`. On Unix, the directory is mode `0700` and private files are mode `0600`. The private key is never printed and an existing identity is never overwritten.

## Enroll a provider node

After the control-plane Worker has been deployed, the Neon migration applied, and `DATABASE_URL` configured as a Worker secret:

```sh
./target/release/nelroot-cloud-node enroll --url https://YOUR-WORKER.workers.dev --name my-node
```

The agent requests a short-lived challenge, signs its decoded bytes with its local Ed25519 private key, and submits the signature for verification. The API returns a node-scoped token once. The agent stores it in `~/.config/nelroot-cloud/node-credentials.json` with owner-only permissions on Unix.

Do not paste the token into chat, commit it, or share the credentials file. If enrollment succeeds remotely but the credentials file cannot be saved, contact the project maintainer before trying to enroll the same identity again.

## Send a heartbeat

```sh
./target/release/nelroot-cloud-node heartbeat
```

This sends one authenticated heartbeat. The API reports the node as online when it accepts the heartbeat. Run it periodically from the provider's own scheduler if desired; the agent does not install a background service automatically.

## Current limitations

- Enrollment and heartbeat are implemented in the API and Rust agent, but must be configured and deployed before they work.
- There is no automatic heartbeat daemon yet.
- There is no token rotation or self-service revocation endpoint yet.
- Enrollment does not authorize workloads. The agent remains preflight/heartbeat-only.
- No tenant shell, process execution, terminal WebSocket, snapshot, or scheduler path is enabled.

## Security gate

Public workloads remain disabled until isolation, resource limits, credential rotation/revocation, abuse controls, audit trail, and adversarial tests are implemented and reviewed. Rootless execution alone is not proof of isolation.
