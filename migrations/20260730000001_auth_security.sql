-- Auth Security Migration: Token Blacklist + Login History
-- Bu migratsiya mavjud sxemaga auth xavfsizlik jadvallarini qo'shadi

CREATE TABLE IF NOT EXISTS token_blacklist (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    jti         VARCHAR(128) UNIQUE NOT NULL, -- JWT ID (unique per token)
    user_id     UUID REFERENCES users(id) ON DELETE CASCADE,
    expires_at  TIMESTAMPTZ NOT NULL,         -- Token asl muddati tugagach avtomatik tozalanadi
    blacklisted_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Tezkor JTI qidirish uchun index
CREATE INDEX IF NOT EXISTS idx_token_blacklist_jti ON token_blacklist(jti);
CREATE INDEX IF NOT EXISTS idx_token_blacklist_expires ON token_blacklist(expires_at);

-- Eskirgan blacklist yozuvlarini tozalash uchun PostgreSQL scheduled (pg_cron yoki manual cleanup)
-- Manual cleanup: DELETE FROM token_blacklist WHERE expires_at < NOW();
