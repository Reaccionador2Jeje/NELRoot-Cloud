# Colosal Linux

Colosal Linux is the Debian 13-based operating-system distribution for operating community and personal Linux cloud nodes. It is the node OS and operator experience; the NELRoot Cloud control plane remains the independently hosted coordination service.

The name and visual identity refer to monumental data-center infrastructure and golem-like guardians: sturdy, deliberate, industrial, dependable. The interface should feel like a carefully designed traditional server product, not a science-fiction AI dashboard.

## Product goals

- Install on x86_64 Debian-compatible hardware using network installation (PXE/netboot).
- Turn a machine into an explicitly consented provider node.
- Host Linux containers and, where hardware supports it, KVM virtual machines.
- Join other independently operated nodes without trusting them by default.
- Offer personal-cloud and community-provider operation profiles.
- Let a laptop or desktop sleep without making its local compute magically remain available.

## The Colossal Sleep mechanism

A powered-off or suspended computer cannot execute containers, virtual machines, network services, or storage tasks. Colosal Sleep is therefore a **workload handoff and host power-management protocol**, not a trick that keeps a sleeping CPU running.

The managed control plane must remain independent of the operator's laptop. It records desired workload state, node leases, placement, and durable workspace snapshots. Compute continues only on other eligible provider nodes or managed infrastructure.

### States

- `ACTIVE`: node accepts placements within its advertised capacity.
- `DRAINING`: node is removed from new scheduling; existing workloads are inventoried and prepared for handoff.
- `HANDOFF`: workloads are migrated when supported or checkpointed and restored elsewhere.
- `SLEEP_READY`: every workload has a confirmed destination or has been explicitly stopped according to its owner's policy; durable data is verified.
- `DORMANT`: host is suspended or powered off and cannot provide compute.
- `RESUMING`: host boots, verifies its identity and local storage, reconciles desired state, and only then becomes eligible again.
- `DEGRADED`: handoff, snapshot verification, or peer capacity failed. The system must not claim that services remain available.

### Sleep workflow

1. Operator requests Sleep from the local console or dashboard.
2. Control plane marks the node as draining and excludes it from new placements.
3. Node agent inventories workloads and asks the scheduler for eligible destinations.
4. For compatible VMs, a future migration backend may use hypervisor live migration only when CPU, hypervisor, network, storage, and version compatibility are verified.
5. For containers and non-live-migratable VMs, the runtime quiesces the workload, creates an application-consistent snapshot where supported, uploads/encrypts it, verifies its digest, and restores it on a destination node.
6. The destination must pass health checks and acknowledge ownership before the source is stopped. This avoids losing the only running copy.
7. Persistent workspace data is checked independently from ephemeral VM memory. A VM memory checkpoint is not a substitute for durable application storage.
8. When every workload has a healthy destination or an explicit stop policy, the control plane confirms `SLEEP_READY`.
9. The local power manager may now suspend or power off the host.
10. On resume, the node agent authenticates, reports fresh capabilities, reconciles storage and runtime state, and rejoins scheduling only after health checks.

### When no other node is available

There is no way to keep a workload running on a single sleeping laptop. The operator chooses a policy per workload:

- **Keep available:** do not suspend this host until a destination is found. Explain that sleep is blocked.
- **Stop safely:** stop the workload and retain a verified durable snapshot. The VPS is unavailable until restarted elsewhere.
- **Allow interruption:** stop the workload and mark it interrupted; never display it as running.
- **Use an external provider:** place the workload on a separately funded or free-tier provider, subject to that provider's quotas and terms.

The default must be **Keep available** for workloads marked production/always-on. The system must never silently discard a running workload or pretend it is still serving traffic.

### Personal cloud and community modes

- **Personal mode:** one owner controls the account, nodes, VPS instances, and sleep policies. Additional peer nodes can be explicitly trusted and added later.
- **Community mode:** independent providers contribute capacity. Each provider controls its machine and can withdraw it. Placement requires policy, capacity reservation, isolation eligibility, and a fresh heartbeat.
- Both modes use the same signed node identity and lifecycle protocol. A community node is not automatically trusted with another provider's data.

### Network and wake behavior

- The control plane and public dashboard must not be hosted on the laptop node.
- Nodes establish outbound authenticated connections; do not require exposing the Incus API or SSH to the public internet.
- Wake-on-LAN is an optional convenience, not an availability mechanism. It depends on hardware, firmware, network topology, and a reachable device on the local network.
- If a sleeping node cannot be reached, other nodes and the control plane continue independently.

## Safety and correctness invariants

1. Never suspend before workload handoff or explicit stop-policy completion.
2. Never mark a workload running without a healthy destination heartbeat.
3. Never delete the source copy until destination health and data integrity are confirmed.
4. Never use an untrusted provider for a workload without explicit placement consent and the required isolation policy.
5. Never expose Incus or hypervisor management sockets to tenants or the public internet.
6. Show users the real state: running, migrating, stopped, interrupted, or unavailable.
7. Preserve audit events for drain, migration, snapshot, restore, power transition, and resume.
8. A node's missing heartbeat removes its capacity from scheduling; it does not imply that its workloads migrated.

## Colossal visual direction

- Materials: graphite, dark iron, concrete, muted stone, restrained amber status lights.
- Motifs: monumental server racks, structural beams, carved geometric marks, guardian/golem silhouettes used sparingly.
- Typography: readable humanist sans-serif for UI, monospaced text only for terminal and technical values.
- Layout: classic desktop/server administration patterns, compact tables, clear navigation, predictable controls.
- Status colors: green for healthy, amber for draining/warning, red for failure, neutral gray for dormant.
- Avoid excessive gradients, glowing sci-fi panels, AI-generated-looking decoration, and oversized rounded cards.

## Implementation status

This document specifies the required behavior and visual direction. The current node agent supports preflight, signed enrollment, credential rotation/revocation, and heartbeats; it does **not** yet implement workload execution, migration, snapshots, or sleep orchestration. The sleep control must remain unavailable until the scheduler, runtime, durable storage, destination health checks, and failure recovery are implemented and tested.
