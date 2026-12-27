-- sdkwork:migration
-- id: 202612270001_knowledge_space_category
-- engine: sqlite
-- module: knowledgebase
-- purpose: Test-fixture mirror of the PostgreSQL independent knowledge-space
--          category table and space category column.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: lightweight
-- contract_version: 1.8.0

CREATE TABLE IF NOT EXISTS kb_space_category (
    id BIGINT NOT NULL,
    uuid TEXT NOT NULL,
    tenant_id INTEGER NOT NULL,
    organization_id INTEGER NOT NULL DEFAULT 0,
    code TEXT NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_system INTEGER NOT NULL DEFAULT 0 CHECK (is_system IN (0, 1)),
    created_by INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (id),
    CHECK (tenant_id > 0),
    CHECK (organization_id >= 0),
    CHECK (length(trim(code)) > 0),
    CHECK (length(trim(name)) > 0)
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_kb_space_category_uuid
    ON kb_space_category (tenant_id, organization_id, uuid);

CREATE UNIQUE INDEX IF NOT EXISTS uk_kb_space_category_code
    ON kb_space_category (tenant_id, organization_id, code);

CREATE INDEX IF NOT EXISTS idx_kb_space_category_sort
    ON kb_space_category (tenant_id, organization_id, sort_order, id);

ALTER TABLE kb_space ADD COLUMN category TEXT NOT NULL DEFAULT 'general';

CREATE INDEX IF NOT EXISTS idx_kb_space_category
    ON kb_space (tenant_id, organization_id, category, status);
