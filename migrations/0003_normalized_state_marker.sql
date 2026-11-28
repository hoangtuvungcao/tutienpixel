-- PostgreSQL is the durable source of truth for game state. Older versions
-- duplicated every account, market listing and sect in a JSONB snapshot only
-- so they could reconcile an ambiguous COMMIT acknowledgement. Replace that
-- growing payload with a compact transaction marker while retaining the old
-- row untouched for operator-led recovery/rollback review.
CREATE TABLE IF NOT EXISTS game_state_commit_marker (
    id SMALLINT PRIMARY KEY CHECK (id = 1),
    commit_id TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO game_state_commit_marker (id, commit_id, updated_at)
SELECT 1, commit_id, updated_at
FROM game_state_snapshot
WHERE id = 1
ON CONFLICT (id) DO NOTHING;

COMMENT ON TABLE game_state_snapshot IS
    'Legacy recovery archive only. Current code reads normalized accounts, characters, market_listings and sects; do not use this stale row as live state.';
