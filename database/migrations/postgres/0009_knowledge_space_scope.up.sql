-- sdkwork:migration
-- id: 202612120001_knowledge_space_scope
-- engine: postgres
-- module: knowledgebase
-- purpose: Classify every knowledge space by ownership/publishing scope so clients can
--   present personal, team, public, and enterprise knowledge bases as separate views
--   instead of one undifferentiated list. `scope` is one of `personal` (owned by one
--   user), `team` (owned by a group/team subject, including IM group-managed spaces),
--   `public` (published for every tenant member to read), and `enterprise`
--   (organization-official space maintained by organization administrators). Fresh
--   installs receive the column from the folded baseline; this migration converges
--   initialized environments. Legacy rows backfill to `personal` when they carry a
--   recorded creator, and to `team` when no creator was recorded but the space is
--   organization-scoped (org/group/system-created shared spaces); no legacy row can be
--   proven `public` or `enterprise`, so those values are only assigned explicitly
--   through the create/update contract going forward.
-- reversible: false
-- rollback: forward-fix (the column is additive and carries a constant default; dropping
--   it would discard classification evidence, so repair forward instead)
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s
-- contract_version: 1.8.0
-- rewrite_expectation: column addition with a constant default only; no table rewrite.
--   The backfill rewrites only organization-scoped rows with no recorded creator.
-- cancellation: cancel and rerun the idempotent ALTER, index, and backfill
-- replication_impact: catalog change plus a bounded UPDATE of legacy space rows
-- recovery: rerun the idempotent statements after lock contention
--
-- The scope index backs the server-side scope filter on space listing, which always
-- runs inside one tenant/organization scope: (tenant_id, organization_id, scope,
-- status) keeps the filtered keyset page off a sequential scan as spaces grow.
--
-- `kb_space` runs with FORCE ROW LEVEL SECURITY, so an unscoped migration connection
-- would silently match zero rows. Dropping FORCE for the length of this transaction
-- lets the backfill reach every scope, and the table-level lock it takes is released
-- when the transaction commits. ENABLE ROW LEVEL SECURITY and the organization policy
-- stay in place for business sessions the whole time, and the state is restored
-- before COMMIT (same window pattern as 0008).

BEGIN;

SET LOCAL lock_timeout = '2s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE kb_space
    ADD COLUMN IF NOT EXISTS scope VARCHAR(32) NOT NULL DEFAULT 'personal'
        CHECK (scope IN ('personal', 'team', 'public', 'enterprise'));

CREATE INDEX IF NOT EXISTS idx_kb_space_scope
    ON kb_space (tenant_id, organization_id, scope, status);

ALTER TABLE kb_space NO FORCE ROW LEVEL SECURITY;

UPDATE kb_space
SET scope = 'team'
WHERE scope = 'personal'
  AND created_by = 0
  AND organization_id > 0;

ALTER TABLE kb_space FORCE ROW LEVEL SECURITY;

COMMIT;
