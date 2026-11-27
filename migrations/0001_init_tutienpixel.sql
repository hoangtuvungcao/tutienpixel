-- ============================================================================
-- Tu Tiên Pixel Online — PostgreSQL 16 Relational Schema
-- ============================================================================

CREATE TABLE IF NOT EXISTS accounts (
    user_id VARCHAR(64) PRIMARY KEY,
    username VARCHAR(64) UNIQUE NOT NULL,
    email VARCHAR(255) NOT NULL,
    linked_email VARCHAR(255),
    linked_email_verified BOOLEAN NOT NULL DEFAULT FALSE,
    recovery_code VARCHAR(32),
    password_hash TEXT NOT NULL,
    token VARCHAR(128) UNIQUE NOT NULL,
    is_guest BOOLEAN NOT NULL DEFAULT FALSE,
    has_char BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_accounts_username ON accounts(username);
CREATE INDEX IF NOT EXISTS idx_accounts_token ON accounts(token);

CREATE TABLE IF NOT EXISTS characters (
    user_id VARCHAR(64) PRIMARY KEY REFERENCES accounts(user_id) ON DELETE CASCADE,
    char_name VARCHAR(64) NOT NULL,
    realm_id VARCHAR(32) NOT NULL DEFAULT 'pham_nhan',
    exp BIGINT NOT NULL DEFAULT 0,
    stones BIGINT NOT NULL DEFAULT 500,
    sat_nghiep INT NOT NULL DEFAULT 0,
    co_den BOOLEAN NOT NULL DEFAULT FALSE,
    linh_can VARCHAR(32),
    dao_path VARCHAR(32),
    map_id VARCHAR(64) NOT NULL DEFAULT 'tan_vien',
    khu INT NOT NULL DEFAULT 1,
    pos_x DOUBLE PRECISION NOT NULL DEFAULT 272.0,
    pos_y DOUBLE PRECISION NOT NULL DEFAULT 848.0,
    dir INT NOT NULL DEFAULT 0,
    bag_slots INT NOT NULL DEFAULT 90,
    quest_stage INT NOT NULL DEFAULT 0,
    kills BIGINT NOT NULL DEFAULT 0,
    patrol_kills BIGINT NOT NULL DEFAULT 0,
    duoc_cong BIGINT NOT NULL DEFAULT 0,
    appearance JSONB NOT NULL DEFAULT '{}'::jsonb,
    equipment JSONB NOT NULL DEFAULT '{}'::jsonb,
    bag JSONB NOT NULL DEFAULT '{}'::jsonb,
    save_state JSONB NOT NULL DEFAULT '{}'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_characters_map_khu ON characters(map_id, khu);
CREATE INDEX IF NOT EXISTS idx_characters_exp ON characters(exp DESC);

CREATE TABLE IF NOT EXISTS sects (
    id VARCHAR(64) PRIMARY KEY,
    name VARCHAR(128) NOT NULL,
    faction VARCHAR(32) NOT NULL DEFAULT 'chinh',
    leader_id VARCHAR(64) NOT NULL,
    leader_name VARCHAR(64) NOT NULL,
    level INT NOT NULL DEFAULT 1,
    treasury_stones BIGINT NOT NULL DEFAULT 1000,
    notice TEXT NOT NULL DEFAULT '',
    emblem JSONB NOT NULL DEFAULT '{}'::jsonb,
    members JSONB NOT NULL DEFAULT '[]'::jsonb,
    applications JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS market_listings (
    id VARCHAR(64) PRIMARY KEY,
    seller_id VARCHAR(64) NOT NULL,
    seller_name VARCHAR(64) NOT NULL,
    item_id VARCHAR(64) NOT NULL,
    qty INT NOT NULL DEFAULT 1,
    price BIGINT NOT NULL DEFAULT 100,
    created_at BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS items_catalog (
    item_id VARCHAR(64) PRIMARY KEY,
    name VARCHAR(128) NOT NULL,
    item_type VARCHAR(64) NOT NULL,
    slot VARCHAR(32),
    grade VARCHAR(64),
    data JSONB NOT NULL
);

CREATE TABLE IF NOT EXISTS skills_catalog (
    skill_id VARCHAR(64) PRIMARY KEY,
    name VARCHAR(128) NOT NULL,
    element VARCHAR(32),
    shape VARCHAR(32),
    data JSONB NOT NULL
);

CREATE TABLE IF NOT EXISTS maps_catalog (
    map_id VARCHAR(64) PRIMARY KEY,
    name VARCHAR(128) NOT NULL,
    scope VARCHAR(32) NOT NULL DEFAULT 'shared',
    width INT NOT NULL DEFAULT 40,
    height INT NOT NULL DEFAULT 30,
    data JSONB NOT NULL
);

CREATE TABLE IF NOT EXISTS gift_codes (
    code VARCHAR(64) PRIMARY KEY,
    reward_stones BIGINT NOT NULL DEFAULT 2000,
    reward_exp BIGINT NOT NULL DEFAULT 500,
    reward_items JSONB NOT NULL DEFAULT '{"truc_co_dan": 2, "bao_menh_phu": 5}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO gift_codes (code, reward_stones, reward_exp, reward_items)
VALUES
    ('TANTHU', 2000, 500, '{"truc_co_dan": 2, "bao_menh_phu": 5, "tu_khi_dan": 5}'::jsonb),
    ('TUTIEN', 5000, 1000, '{"truc_co_dan": 3, "luyen_khi_dan": 5, "pha_canh_dan": 5}'::jsonb),
    ('VIP2026', 10000, 2500, '{"thanh_minh_kiem": 1, "ngung_nguyen_dan": 2, "bao_menh_phu": 10}'::jsonb)
ON CONFLICT (code) DO NOTHING;
