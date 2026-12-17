# API v1

Base path: `/v1`. TLS is mandatory. Node credentials are scoped to one provider node.

## Active routes

| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | Service and dependency status |
| POST | `/nodes/enrollment-challenges` | Issue a short-lived Ed25519 enrollment challenge |
| POST | `/nodes/register` | Verify challenge signature and register a provider node |
| POST | `/nodes/heartbeat` | Authenticate a node token and update its online status |
| POST | `/nodes/credentials/rotate` | Replace the current node token; old token becomes invalid immediately |
| POST | `/nodes/revoke` | Revoke this node's credentials and disable further heartbeats |

All node routes above require migrations `0001_provider_nodes.sql` and `0002_provider_federation.sql` (in order) and `DATABASE_URL` configured as a Worker secret. If the database is absent, the route fails closed with HTTP 503.

## Enrollment protocol

1. The agent sends its 32-byte Ed25519 public key (hex) to `POST /v1/nodes/enrollment-challenges`.
2. The API returns a random 32-byte challenge, encoded as base64url, valid for five minutes. A public key can request at most one outstanding challenge per 30 seconds.
3. The agent signs the decoded challenge bytes with its local private key.
4. The agent submits the challenge ID, public key, signature, display name, provider kind (community or professional), and optional organization/region metadata to `POST /v1/nodes/register`. Provider kind defaults to community.
5. The API verifies the Ed25519 signature and atomically consumes the challenge while creating the node record.
6. The API returns a random node-scoped bearer token once. Only its SHA-256 hash is stored in Neon. The provider must store the token with owner-only file permissions.

Registration records provider_kind, optional organization_name and region. Community nodes receive verification_status=self_declared; professional nodes receive verification_status=pending_review. These labels are descriptive policy metadata, not workload authorization. Professional status cannot be self-approved. Apply migrations 0001_provider_nodes.sql and 0002_provider_federation.sql before deploying this API version.

Registration creates a node in `offline` state. A successful authenticated heartbeat changes it to `online`; heartbeats are rate-limited to one persisted update every 20 seconds. Unknown, revoked, or invalid tokens receive HTTP 401. The provider can rotate its own token with `POST /v1/nodes/credentials/rotate`; the previous token is invalidated atomically and the new token is returned once. A provider can permanently revoke its own node with `POST /v1/nodes/revoke`; revoked nodes cannot heartbeat or rotate credentials. The `ncloud-node rotate` CLI command performs rotation and atomically replaces the local owner-only credential file. The `ncloud-node revoke` command asks for confirmation, revokes the remote token, then deletes the local credential file; the Ed25519 identity file is retained.

## Not enabled

- Shell creation, process execution, terminal WebSockets, snapshots, and tenant access remain disabled.
- Provider registration does not grant a node permission to execute user workloads.
- There is no administrator listing or cross-node management endpoint. Each provider can only rotate or revoke the node represented by its own bearer token.
- Configure Cloudflare rate limiting for the enrollment endpoints before exposing them publicly. The per-key challenge cooldown is not a global abuse-control system.

## Planned routes

| Method | Path | Purpose |
|---|---|---|
| POST | `/auth/register` | Register a user |
| POST | `/auth/login` | Login |
| GET | `/users/me` | Current account |
| GET | `/images` | Verified image catalog |
| POST | `/shells` | Request shell |
| GET | `/shells` | List own shells |
| GET | `/shells/:id` | Read own shell |
| POST | `/shells/:id/start` | Start |
| POST | `/shells/:id/stop` | Stop |
| DELETE | `/shells/:id` | Delete |

Shell creation will be asynchronous. It must return `queued` or `provisioning` until a provider confirms readiness; it must never claim `running` prematurely.
