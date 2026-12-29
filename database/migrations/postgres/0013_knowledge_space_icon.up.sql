-- sdkwork:migration
-- id: 202612290001_knowledge_space_icon
-- engine: postgres
-- module: knowledgebase
-- purpose: Record the short avatar/icon glyph chosen for a knowledge space so
--   enterprise administration and client surfaces can render the same
--   knowledge-base avatar from persisted data instead of client-local state.
--   The column holds an icon/emoji token, never a browser Data URL or media
--   path. Fresh installs receive the column from the folded baseline.
-- reversible: false
-- rollback: forward-fix (the column is additive and only carries presentation
--   metadata; dropping it would discard creator-chosen avatars)
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s
-- contract_version: 1.9.0
-- rewrite_expectation: column addition only; no table rewrite.
-- cancellation: cancel and rerun the idempotent ALTER statement
-- replication_impact: catalog change only
-- recovery: rerun the idempotent statement after lock contention

BEGIN;

SET LOCAL lock_timeout = '2s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE kb_space
    ADD COLUMN IF NOT EXISTS icon VARCHAR(64);

COMMIT;
