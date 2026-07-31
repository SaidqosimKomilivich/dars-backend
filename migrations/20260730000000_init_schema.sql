-- Complete Production PostgreSQL Schema for Psixologik Tarbiya Platform

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";

-- Dynamic Trigger Function for Updated At
CREATE OR REPLACE FUNCTION trigger_set_timestamp()
RETURNS TRIGGER AS $$
BEGIN
  NEW.updated_at = NOW();
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- 1. Roles Table
CREATE TABLE IF NOT EXISTS roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(50) UNIQUE NOT NULL,
    description TEXT,
    is_system BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 2. Users Table
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    full_name VARCHAR(100) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 3. User Roles Bridge Table
CREATE TABLE IF NOT EXISTS user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, role_id)
);

-- 4. Categories Table
CREATE TABLE IF NOT EXISTS categories (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    parent_id UUID REFERENCES categories(id) ON DELETE SET NULL,
    title VARCHAR(150) NOT NULL,
    slug VARCHAR(160) UNIQUE NOT NULL,
    description TEXT,
    icon VARCHAR(100),
    display_order INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 5. Topics Table
CREATE TABLE IF NOT EXISTS topics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    category_id UUID REFERENCES categories(id) ON DELETE SET NULL,
    author_id UUID REFERENCES users(id) ON DELETE SET NULL,
    title VARCHAR(255) NOT NULL,
    slug VARCHAR(270) UNIQUE NOT NULL,
    summary TEXT,
    content_html TEXT NOT NULL DEFAULT '',
    is_published BOOLEAN NOT NULL DEFAULT TRUE,
    published_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    views_count INT NOT NULL DEFAULT 0 CHECK (views_count >= 0),
    display_order INT NOT NULL DEFAULT 0,
    search_vector TSVECTOR,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 6. Topic Contents (Versioning)
CREATE TABLE IF NOT EXISTS topic_contents (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    content_html TEXT NOT NULL,
    content_markdown TEXT,
    version INT NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT unique_topic_version UNIQUE (topic_id, version)
);

-- 7. Media Files (Metadata Only)
CREATE TABLE IF NOT EXISTS media_files (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    original_name VARCHAR(255) NOT NULL,
    stored_name VARCHAR(255) UNIQUE NOT NULL,
    storage_driver VARCHAR(20) NOT NULL DEFAULT 'LOCAL' CHECK (storage_driver IN ('LOCAL', 'S3', 'MINIO')),
    storage_path VARCHAR(500) NOT NULL,
    public_url VARCHAR(500) NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    file_size BIGINT NOT NULL CHECK (file_size > 0),
    media_type VARCHAR(20) NOT NULL CHECK (media_type IN ('IMAGE', 'VIDEO', 'DOCUMENT', 'OTHER')),
    file_path VARCHAR(500) GENERATED ALWAYS AS (storage_path) STORED,
    file_type VARCHAR(20) GENERATED ALWAYS AS (media_type) STORED,
    uploaded_by UUID REFERENCES users(id) ON DELETE SET NULL,
    uploaded_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 8. Image Metadata
CREATE TABLE IF NOT EXISTS image_metadata (
    media_id UUID PRIMARY KEY REFERENCES media_files(id) ON DELETE CASCADE,
    width INT CHECK (width > 0),
    height INT CHECK (height > 0),
    thumbnail_path VARCHAR(500),
    alt_text VARCHAR(255)
);

-- 9. Video Metadata
CREATE TABLE IF NOT EXISTS video_metadata (
    media_id UUID PRIMARY KEY REFERENCES media_files(id) ON DELETE CASCADE,
    duration_seconds INT CHECK (duration_seconds >= 0),
    resolution VARCHAR(20),
    codec VARCHAR(50),
    thumbnail_path VARCHAR(500)
);

-- 10. Document Metadata
CREATE TABLE IF NOT EXISTS document_metadata (
    media_id UUID PRIMARY KEY REFERENCES media_files(id) ON DELETE CASCADE,
    page_count INT CHECK (page_count >= 0),
    document_format VARCHAR(20)
);

-- 11. Topic Media Bridge Table
CREATE TABLE IF NOT EXISTS topic_media (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    topic_id UUID NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
    media_id UUID NOT NULL REFERENCES media_files(id) ON DELETE CASCADE,
    display_order INT NOT NULL DEFAULT 0,
    caption VARCHAR(255),
    UNIQUE(topic_id, media_id)
);

-- 12. Refresh Tokens
CREATE TABLE IF NOT EXISTS refresh_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash VARCHAR(255) UNIQUE NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    is_revoked BOOLEAN NOT NULL DEFAULT FALSE,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 13. Login History
CREATE TABLE IF NOT EXISTS login_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    username_attempt VARCHAR(50) NOT NULL,
    ip_address INET NOT NULL,
    user_agent TEXT,
    status VARCHAR(20) NOT NULL CHECK (status IN ('SUCCESS', 'FAILED', 'BLOCKED')),
    failure_reason VARCHAR(255),
    logged_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 14. Audit Logs
CREATE TABLE IF NOT EXISTS audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(50) NOT NULL,
    entity_name VARCHAR(50) NOT NULL,
    entity_id UUID,
    old_values JSONB,
    new_values JSONB,
    ip_address INET,
    user_agent TEXT,
    timestamp TIMESTAMPTZ GENERATED ALWAYS AS (created_at) STORED,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- 15. Settings Table
CREATE TABLE IF NOT EXISTS settings (
    key VARCHAR(100) PRIMARY KEY,
    value JSONB NOT NULL,
    description TEXT,
    is_public BOOLEAN NOT NULL DEFAULT FALSE,
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for Production Optimizations
CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);
CREATE INDEX IF NOT EXISTS idx_categories_slug ON categories(slug);
CREATE INDEX IF NOT EXISTS idx_topics_slug ON topics(slug);
CREATE INDEX IF NOT EXISTS idx_topics_published_order ON topics(display_order ASC, created_at DESC) WHERE is_published = TRUE;
CREATE INDEX IF NOT EXISTS idx_topics_search_vector ON topics USING GIN(search_vector);
CREATE INDEX IF NOT EXISTS idx_media_files_type ON media_files(media_type);
CREATE INDEX IF NOT EXISTS idx_audit_logs_json ON audit_logs USING GIN(new_values);
CREATE INDEX IF NOT EXISTS idx_refresh_tokens_user ON refresh_tokens(user_id) WHERE is_revoked = FALSE;

-- Initial Seed Data
INSERT INTO roles (name, description, is_system) VALUES
('SUPER_ADMIN', 'Tizimning to''liq huquqli egasi', TRUE),
('ADMIN', 'Mavzular va media fayllarni boshqaruvchi administrator', TRUE)
ON CONFLICT (name) DO NOTHING;

INSERT INTO users (username, password_hash, full_name) VALUES
('admin', '$argon2id$v=19$m=19456,t=2,p=1$MkdRTVh1SXZjVkZTMmpkQQ$W7XlS9W4V02cI4LwQZkI0K+J9l0n7XlW8v8k9L0l1m2', 'Bosh Administrator')
ON CONFLICT (username) DO NOTHING;

INSERT INTO categories (title, slug, description, display_order) VALUES
('Shaxs Psixologiyasi', 'shaxs-psixologiyasi', 'Shaxsning shakllanishi va xarakter xususiyatlari', 1),
('Yosh Psixologiyasi', 'yosh-psixologiyasi', 'Bolalik va o''smirlik davridagi tarbiya', 2)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO settings (key, value, description, is_public) VALUES
('site_name', '"Psixologik Tarbiya"', 'Platformaning rasmiy nomi', TRUE)
ON CONFLICT (key) DO NOTHING;
