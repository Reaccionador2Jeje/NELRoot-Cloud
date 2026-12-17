# Provider program

NELRoot Cloud accepts two provider classes: community organizations and professional hosting operators. Both contribute independently operated Linux towers or servers; neither requires the project maintainer's personal computer.

## Community providers

Examples: universities, school or research labs with appropriate authorization, nonprofits, open-source communities, and volunteer compute groups.

- Enroll with --provider-kind community (the default).
- Organization name and region are optional descriptive metadata.
- Registration is self-declared; it is not identity verification, a security audit, or permission to run tenant workloads.
- Capacity must be explicitly capped by the operator.

## Professional providers

Examples: hosting companies, colocation operators, and data centers.

- Enroll with --provider-kind professional.
- Supply --organization and --region where applicable.
- API records begin with verification_status=pending_review.
- Professional status is a claim until reviewed by an authorized project process. No public self-service approval endpoint exists.
- Professional nodes are not automatically trusted or allowed to execute workloads.

## Tower architecture and operation

Each provider operates its own always-on tower/server and supervises the Node Agent with its own service manager (systemd, OpenRC, or equivalent). The agent initiates outbound HTTPS heartbeats; no inbound SSH or public host port is required by the control plane. The tower must not be a personal workstation expected to be shut down daily.

Provider responsibilities:

- Keep the host patched and physically/network administrated by the provider.
- Set explicit CPU, memory, disk, and concurrency ceilings below the host's total capacity.
- Keep tenant data separate from host and other tenants.
- Provide stable power, connectivity, monitoring, and an incident contact.
- Revoke the node token if the host is decommissioned or compromised.

## Install and enroll

Build the agent with stable Rust:

    cargo build --release -p nelroot-cloud-node
    ./target/release/nelroot-cloud-node check
    ./target/release/nelroot-cloud-node identity

Community enrollment:

    ./target/release/nelroot-cloud-node enroll --url https://YOUR-WORKER.workers.dev --name community-tower-01 --provider-kind community --organization "Example University Lab" --region cl-scl

Professional enrollment:

    ./target/release/nelroot-cloud-node enroll --url https://YOUR-WORKER.workers.dev --name provider-tower-01 --provider-kind professional --organization "Example Hosting" --region cl-scl

The API returns a node-scoped token once. The agent stores it in ~/.config/nelroot-cloud/node-credentials.json with owner-only permissions on Unix. Never commit or share that file or the private identity file.

## Heartbeats and credentials

    ./target/release/nelroot-cloud-node heartbeat
    ./target/release/nelroot-cloud-node rotate
    ./target/release/nelroot-cloud-node revoke

Heartbeat is currently a one-shot command. A systemd oneshot service and 30-second timer are provided in deploy/systemd. Install the agent binary at /usr/local/bin/nelroot-cloud-node, create a dedicated nelroot-cloud system user, enroll as that user so credentials live in its home directory, then install both unit files into /etc/systemd/system and enable the timer with systemctl enable --now nelroot-cloud-heartbeat.timer. The timer maintains the provider heartbeat; it does not execute tenant workloads. Rotation replaces the token; revocation permanently disables that node identity.

## Current limitations

- The API and database must be deployed/configured before enrollment works.
- Provider class and professional review metadata are recorded, but there is no admin verification workflow or public node directory yet.
- No scheduler dispatch, runtime process execution, terminal WebSocket, or snapshot restore is enabled.
- Registration and heartbeat do not grant workload permission.
- Cloud hosting quotas and provider uptime are not guaranteed.

Public workloads remain disabled until the security gate in docs/SECURITY.md is completed and reviewed.