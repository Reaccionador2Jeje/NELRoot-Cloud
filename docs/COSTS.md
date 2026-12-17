# Cloudflare cost audit

**Audit date:** 2026-12-17  
**Policy:** NELRoot Cloud must remain deployable on free tiers. A free allowance is not unlimited and is not a permanent price guarantee. Re-check provider pricing before each release.

This audit covers Cloudflare services considered for the NELRoot Cloud control plane. Prices are USD and refer to published plans linked below. Account-specific billing requirements, taxes, payment-method requirements, and regional availability can differ.

## Decision summary

| Service | Free availability | Published free allowance / billing note | NELRoot decision |
|---|---|---|---|
| Workers | Yes | 100,000 requests/day, 10 ms CPU per invocation, 128 MB memory. Daily quota exhaustion causes requests to fail. | **Use Free only.** Keep handlers lightweight; do not upgrade automatically. |
| Pages static assets | Yes | Static asset requests are free and unlimited; Free allows 500 builds/month, one concurrent build, and up to 20,000 files per site. | **Use for dashboard/docs.** Avoid Functions unless necessary. |
| Pages Functions | Yes, under Workers Free | Function requests share Workers Free daily request and CPU limits. | **Optional.** Treat as Workers, not unlimited Pages hosting. |
| D1 | Yes | 5 GB total storage, 5 million rows read/day, 100,000 rows written/day; queries stop when daily limits are reached. | **Optional alternative** to Neon for small metadata workloads. |
| Workers KV | Yes | 1 GB storage; 100,000 reads/day; 1,000 writes, deletes, and list operations/day. | **Cache/config only**, not authoritative relational storage. |
| Durable Objects | Yes, limited Free allowance | Free plan includes 100,000 requests/day and 13,000 GB-s/day; usage beyond free allowance requires Paid. | **Optional later** for coordination/WebSockets. |
| Queues | Yes | 10,000 operations/day; 10,000 queues/account; Free retention is 24 hours. | **Optional** for asynchronous control-plane jobs; design graceful quota failure. |
| Hyperdrive | Yes, limited Free allowance | 100,000 database queries/day on Free. | **Not required** if using Neon directly. |
| R2 Standard | Yes, with monthly free tier | 10 GB-month storage, 1 million Class A operations/month, 10 million Class B operations/month; internet egress is free. Above allowance is billed. Infrequent Access is not covered. | **Not mandatory.** Tigris remains selected object storage; R2 can be an optional adapter only after billing/access checks. |
| Images | Limited Free feature | Up to 5,000 unique transformations/month for externally stored images. Storing and delivering images in Cloudflare Images is Paid. | **Do not use for image storage.** |
| Containers | No Free plan | Available on Workers Paid, which starts at $5/month, plus metered container CPU, memory, disk and possible egress charges. | **Reject.** Never use for Linux shell compute. |
| Workers Paid | Paid | Minimum $5/month per account, before overages and separately billed products. | **Reject as a requirement.** |
| Stream | Paid | Video storage and delivery are billed by usage. | **Not needed.** |
| Vectorize | Limited Free allowance | Free quota exists, but usage/storage above it is billed. | **Not needed** for initial platform. |
| Workers AI | Limited Free allowance | Free daily neuron allowance; paid usage applies above included quota. | **Not needed** for initial platform. |

## Architecture decisions

1. **Workers Free** is the only Cloudflare compute tier assumed by baseline deployment. The API must remain small enough for the 10 ms CPU limit and return explicit unavailable responses when dependencies or quotas are unavailable.
2. **Pages static hosting** serves the dashboard and documentation. Avoid Pages Functions unless requests are budgeted against Workers Free.
3. **Neon remains the planned source of truth** for users, provider records, shell metadata, enrollment state, and audit records. D1 is a possible future alternative, not a second database to maintain.
4. **Tigris remains the planned object storage** for image artifacts and workspace snapshots. Do not silently switch to R2 or assume its free tier is unlimited.
5. **Community provider nodes supply Linux compute.** Cloudflare Workers are the control plane, not the Linux execution environment.
6. **Cloudflare Containers are excluded** because they require Workers Paid and usage-based charges.
7. No deployment, billing upgrade, paid add-on, or storage migration may be performed automatically.

## Cost-control requirements

- Keep the account on Workers Free; never automatically upgrade to Workers Paid.
- Configure usage alerts where available and review Cloudflare billing/usage dashboards.
- Treat quota exhaustion as a normal recoverable condition: return HTTP 429 or 503 with a clear error; do not retry in a tight loop.
- Avoid high-frequency polling. Prefer bounded heartbeat intervals and backoff.
- Do not store large images, Linux root filesystems, or workspace snapshots in KV or D1.
- Do not use Containers, Stream, paid Images storage, Logpush, Cache Reserve, or paid add-ons in the baseline architecture.
- Re-check official pricing and quotas before every production release. Provider pricing and free allowances can change.

## Official sources

- [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/)
- [Workers limits](https://developers.cloudflare.com/workers/platform/limits/)
- [Pages limits (builds, files, domains)](https://developers.cloudflare.com/pages/platform/limits/)
- [Pages Functions pricing](https://developers.cloudflare.com/pages/functions/pricing/)
- [D1 pricing](https://developers.cloudflare.com/d1/platform/pricing/)
- [D1 FAQ](https://developers.cloudflare.com/d1/reference/faq/)
- [Workers KV pricing](https://developers.cloudflare.com/kv/platform/pricing/)
- [Durable Objects overview](https://developers.cloudflare.com/durable-objects/)
- [Queues pricing](https://developers.cloudflare.com/queues/platform/pricing/)
- [R2 pricing](https://developers.cloudflare.com/r2/pricing/)
- [Images pricing](https://developers.cloudflare.com/images/pricing/)
- [Containers pricing](https://developers.cloudflare.com/containers/platform/pricing/)
- [Containers availability](https://developers.cloudflare.com/containers/)
- [Cloudflare usage-based billing overview](https://developers.cloudflare.com/billing/understand/usage-based-billing/)

---
This document is an engineering planning aid, not a billing guarantee. Cloudflare may change prices, limits, eligibility, and account requirements.
