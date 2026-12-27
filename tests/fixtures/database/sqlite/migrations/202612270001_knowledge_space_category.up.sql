-- sdkwork:migration
-- id: 202612270001_knowledge_space_category
-- engine: sqlite
-- module: knowledgebase
-- purpose: Test-fixture mirror of the PostgreSQL knowledge-space category column
--          (database/migrations/postgres/0011_knowledge_space_category.up.sql, folded
--          into the PostgreSQL baseline): classify every space with the
--          PostgreSQL category taxonomy so the fixture schema stays identical to
--          the folded PostgreSQL baseline.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: lightweight
-- contract_version: 1.8.0

ALTER TABLE kb_space ADD COLUMN category TEXT NOT NULL DEFAULT 'general'
    CHECK (category IN (
        'general', 'news', 'article', 'blog', 'report', 'academic', 'copywriting',
        'documentation', 'guide', 'faq', 'policy', 'note', 'novel', 'book', 'script', 'poetry'
    ));

CREATE INDEX IF NOT EXISTS idx_kb_space_category
    ON kb_space (tenant_id, organization_id, category, status);
