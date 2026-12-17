# API v1 (contract)

Base path: `/v1`. TLS is mandatory. Authenticated routes will use short-lived bearer tokens and enforce ownership server-side.

## Planned routes

| Method | Path | Purpose |
|---|---|---|
| POST | `/auth/register` | Register |
| POST | `/auth/login` | Login |
| GET | `/users/me` | Current account |
| GET | `/images` | Verified image catalog |
| POST | `/shells` | Request shell |
| GET | `/shells` | List own shells |
| GET | `/shells/:id` | Read own shell |
| POST | `/shells/:id/start` | Start |
| POST | `/shells/:id/stop` | Stop |
| DELETE | `/shells/:id` | Delete |
| GET | `/nodes` | Aggregate availability |
| POST | `/nodes/register` | Register provider |
| POST | `/nodes/heartbeat` | Authenticated heartbeat |

## Current implementation status

Only `GET /health` is active. Shell and node routes currently return HTTP 503 with an explicit unavailable response. They do not persist state, authenticate providers, or launch workloads.

Shell creation will be asynchronous. It must return `queued` or `provisioning` until a provider confirms readiness; it must never claim `running` prematurely.

The terminal transport is planned as an authenticated WebSocket protocol with input, output, resize, signal, heartbeat, and orderly-close events. Node enrollment requires durable identity, short-lived credentials, rotation, revocation, and replay protection before activation.
