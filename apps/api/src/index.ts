import { neon } from "@neondatabase/serverless";

export interface Env {
  APP_NAME?: string;
  DATABASE_URL?: string;
}

type JsonObject = Record<string, unknown>;

const json = (body: unknown, status = 200): Response =>
  Response.json(body, {
    status,
    headers: {
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
      "Referrer-Policy": "no-referrer",
    },
  });

const unavailable = (feature: string): Response =>
  json({
    error: feature + "_unavailable",
    message: "This capability is not enabled in this build. No state was changed.",
  }, 503);

const badRequest = (message: string): Response =>
  json({ error: "invalid_request", message }, 400);

async function readBody(request: Request): Promise<JsonObject | null> {
  const declaredLength = request.headers.get("content-length");
  if (declaredLength !== null) {
    const length = Number(declaredLength);
    if (!Number.isFinite(length) || length < 0 || length > 8192) return null;
  }
  if (!request.body) return null;

  const reader = request.body.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (total > 8192) {
        await reader.cancel();
        return null;
      }
      chunks.push(value);
    }
    const bytes = new Uint8Array(total);
    let offset = 0;
    for (const chunk of chunks) {
      bytes.set(chunk, offset);
      offset += chunk.byteLength;
    }
    const value: unknown = JSON.parse(new TextDecoder().decode(bytes));
    if (!value || typeof value !== "object" || Array.isArray(value)) return null;
    return value as JsonObject;
  } catch {
    return null;
  } finally {
    reader.releaseLock();
  }
}

function isHex(value: unknown, bytes: number): value is string {
  return typeof value === "string" && new RegExp(`^[0-9a-f]{${bytes * 2}}$`, "i").test(value);
}

function fromHex(value: string): Uint8Array {
  const bytes = new Uint8Array(value.length / 2);
  for (let i = 0; i < bytes.length; i++) {
    bytes[i] = Number.parseInt(value.slice(i * 2, i * 2 + 2), 16);
  }
  return bytes;
}

function toHex(value: Uint8Array): string {
  return Array.from(value, byte => byte.toString(16).padStart(2, "0")).join("");
}

function toBase64Url(value: Uint8Array): string {
  let binary = "";
  for (const byte of value) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/=/g, "").replace(/\+/g, "-").replace(/\//g, "_");
}

function fromBase64Url(value: string): Uint8Array {
  const base64 = value.replace(/-/g, "+").replace(/_/g, "/");
  const padded = base64 + "=".repeat((4 - base64.length % 4) % 4);
  const binary = atob(padded);
  return Uint8Array.from(binary, char => char.charCodeAt(0));
}

async function sha256Hex(value: string): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(value));
  return toHex(new Uint8Array(digest));
}

function getDatabase(env: Env) {
  if (!env.DATABASE_URL) return null;
  return neon(env.DATABASE_URL);
}

async function createEnrollmentChallenge(request: Request, env: Env): Promise<Response> {
  const sql = getDatabase(env);
  if (!sql) return unavailable("node_enrollment");
  const body = await readBody(request);
  if (!body || !isHex(body.public_key_hex, 32)) {
    return badRequest("public_key_hex must be a 32-byte Ed25519 public key encoded as hex.");
  }

  const publicKey = body.public_key_hex.toLowerCase();
  const recent = await sql`
    SELECT id FROM node_enrollment_challenges
    WHERE public_key_hex = ${publicKey}
      AND created_at > now() - interval '30 seconds'
      AND consumed_at IS NULL
    LIMIT 1
  `;
  if (recent.length > 0) {
    return json({ error: "challenge_rate_limited", retry_after_seconds: 30 }, 429);
  }

  const challengeId = crypto.randomUUID();
  const challengeBytes = crypto.getRandomValues(new Uint8Array(32));
  const challenge = toBase64Url(challengeBytes);
  await sql`
    INSERT INTO node_enrollment_challenges
      (id, public_key_hex, challenge, expires_at)
    VALUES
      (${challengeId}, ${publicKey}, ${challenge}, now() + interval '5 minutes')
  `;

  return json({
    challenge_id: challengeId,
    challenge,
    expires_in_seconds: 300,
    signing: "Sign the decoded 32-byte challenge with the Ed25519 private key matching public_key_hex.",
  }, 201);
}

async function registerNode(request: Request, env: Env): Promise<Response> {
  const sql = getDatabase(env);
  if (!sql) return unavailable("node_enrollment");
  const body = await readBody(request);
  if (
    !body ||
    typeof body.challenge_id !== "string" ||
    !/^[0-9a-f-]{36}$/i.test(body.challenge_id) ||
    !isHex(body.public_key_hex, 32) ||
    !isHex(body.signature_hex, 64) ||
    typeof body.name !== "string" ||
    body.name.trim().length < 1 ||
    body.name.trim().length > 64
  ) {
    return badRequest("Expected challenge_id, 32-byte public_key_hex, 64-byte signature_hex, and a 1-64 character name.");
  }

  const publicKeyHex = body.public_key_hex.toLowerCase();
  const challenges = await sql`
    SELECT challenge FROM node_enrollment_challenges
    WHERE id = ${body.challenge_id}
      AND public_key_hex = ${publicKeyHex}
      AND consumed_at IS NULL
      AND expires_at > now()
    LIMIT 1
  `;
  if (challenges.length !== 1) {
    return json({ error: "challenge_invalid_or_expired" }, 401);
  }

  let verified = false;
  try {
    const key = await crypto.subtle.importKey(
      "raw",
      fromHex(publicKeyHex).buffer as ArrayBuffer,
      { name: "Ed25519" },
      false,
      ["verify"],
    );
    verified = await crypto.subtle.verify(
      { name: "Ed25519" },
      key,
      fromHex(body.signature_hex).buffer as ArrayBuffer,
      fromBase64Url(String(challenges[0].challenge)).buffer as ArrayBuffer,
    );
  } catch {
    verified = false;
  }
  if (!verified) return json({ error: "signature_invalid" }, 401);

  const nodeId = crypto.randomUUID();
  const nodeTokenBytes = crypto.getRandomValues(new Uint8Array(32));
  const nodeToken = toBase64Url(nodeTokenBytes);
  const tokenHash = await sha256Hex(nodeToken);
  const name = body.name.trim();
  const providerKind = body.provider_kind === undefined ? "community" : body.provider_kind;
  if (providerKind !== "community" && providerKind !== "professional") {
    return badRequest("provider_kind must be community or professional.");
  }
  const organizationName = typeof body.organization_name === "string" ? body.organization_name.trim() : "";
  if (organizationName.length > 100) return badRequest("organization_name must be at most 100 characters.");
  const region = typeof body.region === "string" ? body.region.trim().toLowerCase() : "";
  if (region.length > 32 || (region && !/^[a-z0-9-]+$/.test(region))) {
    return badRequest("region must be a short lowercase region identifier.");
  }
  const verificationStatus = providerKind === "professional" ? "pending_review" : "self_declared";
  const capabilities = body.capabilities && typeof body.capabilities === "object" &&
    !Array.isArray(body.capabilities) ? JSON.stringify(body.capabilities) : "{}";
  if (capabilities.length > 4096) return badRequest("capabilities exceeds 4096 characters.");

  const inserted = await sql`
    WITH consumed AS (
      UPDATE node_enrollment_challenges
      SET consumed_at = now()
      WHERE id = ${body.challenge_id}
        AND public_key_hex = ${publicKeyHex}
        AND consumed_at IS NULL
        AND expires_at > now()
      RETURNING public_key_hex
    )
    INSERT INTO provider_nodes
      (id, public_key_hex, name, status, token_hash, capabilities, provider_kind, organization_name, region, verification_status)
    SELECT ${nodeId}, public_key_hex, ${name}, 'offline', ${tokenHash}, ${capabilities}::jsonb,
      ${providerKind}, NULLIF(${organizationName}, ''), NULLIF(${region}, ''), ${verificationStatus}
    FROM consumed
    ON CONFLICT (public_key_hex) DO NOTHING
    RETURNING id
  `;
  if (inserted.length !== 1) {
    return json({ error: "challenge_already_used_or_node_exists" }, 409);
  }

  return json({
    node_id: nodeId,
    node_token: nodeToken,
    status: "offline",
    provider_kind: providerKind,
    verification_status: verificationStatus,
    token_notice: "This token is shown once. Store it securely; only its SHA-256 hash is stored by the control plane.",
    workloads_enabled: false,
  }, 201);
}

async function nodeHeartbeat(request: Request, env: Env): Promise<Response> {
  const sql = getDatabase(env);
  if (!sql) return unavailable("node_heartbeat");
  const authorization = request.headers.get("authorization") ?? "";
  const match = /^Bearer ([A-Za-z0-9_-]{40,64})$/.exec(authorization);
  if (!match) return json({ error: "unauthorized" }, 401);

  const tokenHash = await sha256Hex(match[1]);
  const updated = await sql`
    UPDATE provider_nodes
    SET status = 'online', last_seen_at = now()
    WHERE token_hash = ${tokenHash}
      AND revoked_at IS NULL
      AND (last_seen_at IS NULL OR last_seen_at < now() - interval '20 seconds')
    RETURNING id, name, last_seen_at
  `;
  if (updated.length === 1) {
    return json({ node_id: updated[0].id, status: "online", heartbeat_interval_seconds: 30 });
  }

  const known = await sql`
    SELECT id, status FROM provider_nodes
    WHERE token_hash = ${tokenHash} AND revoked_at IS NULL
    LIMIT 1
  `;
  if (known.length === 1) {
    return json({ node_id: known[0].id, status: known[0].status, heartbeat_interval_seconds: 30 });
  }
  return json({ error: "unauthorized" }, 401);
}

async function rotateNodeToken(request: Request, env: Env): Promise<Response> {
  const sql = getDatabase(env);
  if (!sql) return unavailable("node_credentials");
  const authorization = request.headers.get("authorization") ?? "";
  const match = /^Bearer ([A-Za-z0-9_-]{43})$/.exec(authorization);
  if (!match) return json({ error: "unauthorized" }, 401);

  const oldTokenHash = await sha256Hex(match[1]);
  const newToken = toBase64Url(crypto.getRandomValues(new Uint8Array(32)));
  const newTokenHash = await sha256Hex(newToken);
  const updated = await sql`
    UPDATE provider_nodes
    SET token_hash = ${newTokenHash}
    WHERE token_hash = ${oldTokenHash} AND revoked_at IS NULL
    RETURNING id
  `;
  if (updated.length !== 1) return json({ error: "unauthorized" }, 401);

  return json({
    node_id: updated[0].id,
    node_token: newToken,
    token_notice: "The previous token is invalid immediately. Store this new token securely; it is shown once.",
  });
}

async function revokeNode(request: Request, env: Env): Promise<Response> {
  const sql = getDatabase(env);
  if (!sql) return unavailable("node_revocation");
  const authorization = request.headers.get("authorization") ?? "";
  const match = /^Bearer ([A-Za-z0-9_-]{43})$/.exec(authorization);
  if (!match) return json({ error: "unauthorized" }, 401);

  const tokenHash = await sha256Hex(match[1]);
  const updated = await sql`
    UPDATE provider_nodes
    SET status = 'revoked', revoked_at = now()
    WHERE token_hash = ${tokenHash} AND revoked_at IS NULL
    RETURNING id
  `;
  if (updated.length !== 1) return json({ error: "unauthorized" }, 401);
  return json({ node_id: updated[0].id, status: "revoked", workloads_enabled: false });
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const path = url.pathname;

    if (request.method === "GET" && path === "/health") {
      return json({
        status: "ok",
        service: env.APP_NAME ?? "nelroot-cloud-api",
        api_version: "v1",
        database_configured: Boolean(env.DATABASE_URL),
        node_enrollment_enabled: Boolean(env.DATABASE_URL),
        workload_execution_enabled: false,
      });
    }

    if (path === "/v1/nodes/enrollment-challenges" && request.method === "POST") {
      return createEnrollmentChallenge(request, env);
    }
    if (path === "/v1/nodes/register" && request.method === "POST") {
      return registerNode(request, env);
    }
    if (path === "/v1/nodes/heartbeat" && request.method === "POST") {
      return nodeHeartbeat(request, env);
    }
    if (path === "/v1/nodes/credentials/rotate" && request.method === "POST") {
      return rotateNodeToken(request, env);
    }
    if (path === "/v1/nodes/revoke" && request.method === "POST") {
      return revokeNode(request, env);
    }

    if (path === "/v1/shells" || path.startsWith("/v1/shells/")) {
      return unavailable("shell_execution");
    }
    if (path === "/v1/nodes" || path.startsWith("/v1/nodes/")) {
      return unavailable("node_registry");
    }

    return json({ error: "not_found", message: "See the API contract in docs/API.md." }, 404);
  },
};
