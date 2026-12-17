CREATE TABLE IF NOT EXISTS node_enrollment_challenges (
  id UUID PRIMARY KEY,
  public_key_hex CHAR(64) NOT NULL,
  challenge VARCHAR(64) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  expires_at TIMESTAMPTZ NOT NULL,
  consumed_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS node_enrollment_challenges_public_key_created_idx
  ON node_enrollment_challenges (public_key_hex, created_at DESC);

CREATE INDEX IF NOT EXISTS node_enrollment_challenges_expiry_idx
  ON node_enrollment_challenges (expires_at);

CREATE TABLE IF NOT EXISTS provider_nodes (
  id UUID PRIMARY KEY,
  public_key_hex CHAR(64) NOT NULL UNIQUE,
  name VARCHAR(64) NOT NULL,
  status VARCHAR(16) NOT NULL DEFAULT 'offline'
    CHECK (status IN ('offline', 'online', 'revoked')),
  token_hash CHAR(64) NOT NULL UNIQUE,
  capabilities JSONB NOT NULL DEFAULT '{}'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  last_seen_at TIMESTAMPTZ,
  revoked_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS provider_nodes_status_last_seen_idx
  ON provider_nodes (status, last_seen_at DESC);
