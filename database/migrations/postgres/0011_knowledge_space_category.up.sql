-- sdkwork:migration
-- id: 202612270001_knowledge_space_category
-- engine: postgres
-- module: knowledgebase
-- purpose: Classify every knowledge space by content category so automation and skills can
--   select the matching knowledge base for news, articles, and novels without requiring a
--   concrete space id. The taxonomy aligns with schema.org CreativeWork subtypes and common
--   knowledge-management content types: `general` (legacy/default), `news`, `article`, `blog`,
--   `report`, `academic`, `copywriting`, `documentation`, `guide`, `faq`, `policy`, `note`,
--   `novel`, `book`, `script`, and `poetry`. Fresh installs receive the column and index from
--   the folded baseline; this migration converges initialized environments and defaults legacy
--   rows to `general`.
-- reversible: false
-- rollback: forward-fix (the column is additive and carries a constant default; dropping
--   it would discard classification evidence, so repair forward instead)
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s
-- contract_version: 1.8.0
-- rewrite_expectation: column addition with a constant default only; no table rewrite.
-- cancellation: cancel and rerun the idempotent ALTER and index statements
-- replication_impact: catalog change and one organization-scoped category index
-- recovery: rerun the idempotent statements after lock contention
--
-- The category index backs the server-side category filter on space listing, which always
-- runs inside one tenant/organization scope: (tenant_id, organization_id, category, status)
-- keeps the filtered keyset page off a sequential scan as spaces grow.
--
-- `kb_space` runs with FORCE ROW LEVEL SECURITY, so the migration runs within the
-- deployment-scoped connection used by the database lifecycle; no backfill beyond the
-- constant default is required because no legacy row carries category evidence.

BEGIN;

SET LOCAL lock_timeout = '2s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE kb_space
    ADD COLUMN IF NOT EXISTS category VARCHAR(32) NOT NULL DEFAULT 'general'
        CHECK (category IN (
            'general', 'news', 'article', 'blog', 'report', 'academic', 'copywriting',
            'documentation', 'guide', 'faq', 'policy', 'note', 'novel', 'book', 'script', 'poetry'
        ));

CREATE INDEX IF NOT EXISTS idx_kb_space_category
    ON kb_space (tenant_id, organization_id, category, status);

COMMIT;
