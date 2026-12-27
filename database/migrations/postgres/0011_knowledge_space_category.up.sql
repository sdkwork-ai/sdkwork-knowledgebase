-- sdkwork:migration
-- id: 202612270001_knowledge_space_category
-- engine: postgres
-- module: knowledgebase
-- purpose: Introduce an independent, tenant/organization-scoped knowledge-space
--   category table with CRUD maintenance and link every space to a category code.
--   The space column keeps the stable category code while the category catalog owns
--   labels, descriptions, ordering, and system/custom classification lifecycle.
--   Fresh installs receive the table, its indexes, RLS policies, and the space
--   column from the folded baseline; this migration converges initialized
--   environments.
-- reversible: false
-- rollback: forward-fix (the table and column are additive; dropping them would
--   discard category maintenance state, so repair forward instead)
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s
-- contract_version: 1.8.0
-- rewrite_expectation: table addition and column widening only; no table rewrite.
-- cancellation: cancel and rerun the idempotent CREATE/ALTER statements
-- replication_impact: catalog change plus organization-scoped category indexes
-- recovery: rerun the idempotent statements after lock contention
--
-- `kb_space` and `kb_space_category` run with FORCE ROW LEVEL SECURITY. The category
-- table carries the organization_isolation policy in the same shape as every other
-- knowledgebase tenant table.

BEGIN;

SET LOCAL lock_timeout = '2s';
SET LOCAL statement_timeout = '60s';

CREATE TABLE IF NOT EXISTS kb_space_category (
    id BIGINT PRIMARY KEY,
    uuid VARCHAR(64) NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    code VARCHAR(64) NOT NULL,
    name VARCHAR(128) NOT NULL,
    description TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_system INTEGER NOT NULL DEFAULT 0 CHECK (is_system IN (0, 1)),
    created_by BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    version BIGINT NOT NULL DEFAULT 0,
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

ALTER TABLE kb_space_category ENABLE ROW LEVEL SECURITY;
ALTER TABLE kb_space_category FORCE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation ON kb_space_category;
DROP POLICY IF EXISTS organization_isolation ON kb_space_category;
CREATE POLICY organization_isolation ON kb_space_category AS PERMISSIVE FOR ALL TO PUBLIC
    USING (
        tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::bigint
        AND organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::bigint
    )
    WITH CHECK (
        tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::bigint
        AND organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::bigint
    );

ALTER TABLE kb_space
    ADD COLUMN IF NOT EXISTS category VARCHAR(64) NOT NULL DEFAULT 'general';

ALTER TABLE kb_space DROP CONSTRAINT IF EXISTS kb_space_category_check;
ALTER TABLE kb_space ALTER COLUMN category TYPE VARCHAR(64);

CREATE INDEX IF NOT EXISTS idx_kb_space_category
    ON kb_space (tenant_id, organization_id, category, status);

COMMIT;
