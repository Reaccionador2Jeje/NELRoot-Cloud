# API v1 (contract)

Base path: /v1. TLS is mandatory. Authenticated routes use short-lived bearer tokens and enforce ownership server-side.

| Method | Path | Purpose |
|---|---|---|
| POST | /auth/register | Register |
| POST | /auth/login | Login |
| GET | /users/me | Current account |
| GET | /images | Verified image catalog |
| POST | /shells | Request shell |
| GET | /shells | List own shells |
| GET | /shells/:id | Read own shell |
| POST | /shells/:id/start | Start |
| POST | /shells/:id/stop | Stop |
| DELETE | /shells/:id | Delete |
| GET | /nodes | Aggregate availability |
| POST | /nodes/register | Register provider |
| POST | /nodes/heartbeat | Authenticated heartbeat |

Shell creation is asynchronous. Return queued/provisioning until a provider confirms readiness. Terminal transport will use authenticated WebSocket events for input, output, resize, signal, heartbeat, and close.
