-- sdkwork:migration
-- id: 0012_knowledgebase_reference_indexes
-- engine: postgres
-- module: knowledgebase
-- purpose: Add leading supporting indexes for foreign-key/reference columns
--   (DATABASE_SPEC.md section 10.1, DB180) so parent mutations and joins do not
--   scan child tables.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_space_context_binding_space_id
    ON kb_space_context_binding (space_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_group_knowledge_space_event_inbox_tenant_id_org_16837eea
    ON kb_group_knowledge_space_event_inbox (tenant_id, organization_id, binding_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_market_listing_space_id
    ON kb_market_listing (space_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_market_subscription_listing_id
    ON kb_market_subscription (listing_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_site_publication_tenant_id_organization_id_space_id
    ON kb_site_publication (tenant_id, organization_id, space_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_source_file_projection_tenant_id_organization_i_f184cb2b
    ON kb_source_file_projection (tenant_id, organization_id, space_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_source_file_rendition_tenant_id_organization_id_d9141a18
    ON kb_source_file_rendition (tenant_id, organization_id, site_publication_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_provider_binding_tenant_id_organization_id_cred_379252e0
    ON kb_provider_binding (tenant_id, organization_id, credential_reference_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_provider_default_tenant_id_organization_id_cred_a1d30caa
    ON kb_provider_default (tenant_id, organization_id, credential_reference_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_provider_migration_operation_tenant_id_organiza_d8daba0c
    ON kb_provider_migration_operation (tenant_id, organization_id, source_binding_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kb_provider_migration_operation_tenant_id_organiza_9ff58ff2
    ON kb_provider_migration_operation (tenant_id, organization_id, target_binding_id);
