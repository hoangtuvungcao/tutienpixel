-- Runtime persistence extensions introduced after the initial schema.
-- Kept versioned so upgrades are tracked and applied exactly once by SQLx.
ALTER TABLE accounts ALTER COLUMN recovery_code TYPE TEXT;

ALTER TABLE market_listings
    ADD COLUMN IF NOT EXISTS sold BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS claimed BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS auction JSONB;

CREATE TABLE IF NOT EXISTS game_state_snapshot (
    id SMALLINT PRIMARY KEY CHECK (id = 1),
    revision BIGINT NOT NULL DEFAULT 1,
    commit_id TEXT NOT NULL,
    accounts JSONB NOT NULL,
    market JSONB NOT NULL,
    sects JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
