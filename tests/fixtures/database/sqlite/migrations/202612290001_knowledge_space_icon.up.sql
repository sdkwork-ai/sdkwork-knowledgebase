-- sdkwork:migration
-- id: 202612290001_knowledge_space_icon
-- engine: sqlite
-- module: knowledgebase
-- purpose: Test-fixture mirror of the knowledge-space avatar/icon column.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: lightweight
-- contract_version: 1.9.0

ALTER TABLE kb_space ADD COLUMN icon TEXT;
