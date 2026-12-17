ALTER TABLE provider_nodes
  ADD COLUMN IF NOT EXISTS provider_kind VARCHAR(20) NOT NULL DEFAULT 'community'
    CHECK (provider_kind IN ('community', 'professional')),
  ADD COLUMN IF NOT EXISTS organization_name VARCHAR(100),
  ADD COLUMN IF NOT EXISTS region VARCHAR(32),
  ADD COLUMN IF NOT EXISTS verification_status VARCHAR(24) NOT NULL DEFAULT 'self_declared'
    CHECK (verification_status IN ('self_declared', 'pending_review', 'verified', 'rejected'));

CREATE INDEX IF NOT EXISTS provider_nodes_kind_verification_status_idx
  ON provider_nodes (provider_kind, verification_status, status);

COMMENT ON COLUMN provider_nodes.provider_kind IS
  'Provider class declared during enrollment; not a trust or workload authorization decision.';
COMMENT ON COLUMN provider_nodes.verification_status IS
  'Professional providers start pending_review; only an authenticated administrative workflow may change this field.';