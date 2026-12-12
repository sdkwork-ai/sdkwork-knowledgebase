-- sdkwork:migration
-- id: 202612120001_knowledge_space_scope
-- engine: sqlite
-- module: knowledgebase
-- purpose: Test-fixture mirror of the PostgreSQL knowledge-space scope column
--          (database/migrations/postgres/0009_knowledge_space_scope.up.sql, folded
--          into the PostgreSQL baseline): classify every space as personal, team,
--          public, or enterprise so the fixture schema stays identical to the folded
--          PostgreSQL baseline.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: lightweight
-- contract_version: 1.8.0

-- The fixture baseline predates the scope cutover, so the column and its listing
-- index arrive through this migration. The PostgreSQL backfill has no fixture
-- analogue: the reference schema carries no RLS session scope and no seeded legacy
-- space rows.
ALTER TABLE kb_space ADD COLUMN scope TEXT NOT NULL DEFAULT 'personal';

CREATE INDEX IF NOT EXISTS idx_kb_space_scope
    ON kb_space (tenant_id, organization_id, scope, status);
