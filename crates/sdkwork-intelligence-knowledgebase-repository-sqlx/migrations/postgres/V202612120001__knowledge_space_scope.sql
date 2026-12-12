-- Knowledge space ownership/publishing scope (personal/team/public/enterprise).
-- Legacy for contract tests only: runtime PostgreSQL bootstrap uses the
-- application-root `database/` baseline and migration
-- `0009_knowledge_space_scope.up.sql`, which also carries the backfill
-- (organization-scoped rows without a recorded creator become `team`).

ALTER TABLE kb_space
    ADD COLUMN IF NOT EXISTS scope VARCHAR(32) NOT NULL DEFAULT 'personal'
        CHECK (scope IN ('personal', 'team', 'public', 'enterprise'));

CREATE INDEX IF NOT EXISTS idx_kb_space_scope
    ON kb_space (tenant_id, organization_id, scope, status);
