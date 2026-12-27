-- sdkwork:migration
-- id: 0012_knowledgebase_reference_indexes
-- engine: postgres
-- module: knowledgebase
-- purpose: Revert the reference/FK supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_kb_space_context_binding_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_group_knowledge_space_event_inbox_tenant_id_org_16837eea;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_market_listing_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_market_subscription_listing_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_site_publication_tenant_id_organization_id_space_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_source_file_projection_tenant_id_organization_i_f184cb2b;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_source_file_rendition_tenant_id_organization_id_d9141a18;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_provider_binding_tenant_id_organization_id_cred_379252e0;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_provider_default_tenant_id_organization_id_cred_a1d30caa;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_provider_migration_operation_tenant_id_organiza_d8daba0c;
DROP INDEX CONCURRENTLY IF EXISTS idx_kb_provider_migration_operation_tenant_id_organiza_9ff58ff2;
