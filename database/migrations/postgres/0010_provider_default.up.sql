-- sdkwork:migration
-- id: 202612170001_provider_default
-- engine: postgres
-- module: knowledgebase
-- purpose: Persist the tenant/organization-scoped default knowledge Provider so new
--   knowledge spaces and Provider bindings start from the configured implementation.
-- reversible: false
-- rollback: forward-fix (the table is additive; dropping it would discard the configured default)
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s
-- contract_version: 1.8.0
-- rewrite_expectation: table addition only; no existing table rewrite.
-- cancellation: cancel and rerun the idempotent CREATE statements.
-- replication_impact: catalog change and one tenant-scoped singleton index per scope.
-- recovery: rerun the idempotent statements after lock contention.
--
-- The table has no direct space foreign key: a default selects a Provider
-- implementation and optional credential, while the per-space active binding
-- remains the authority that proves an external Provider is usable.

BEGIN;

SET LOCAL lock_timeout = '2s';
SET LOCAL statement_timeout = '30s';

CREATE TABLE IF NOT EXISTS kb_provider_default (
    id BIGINT PRIMARY KEY,
    uuid VARCHAR(64) NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    implementation_id VARCHAR(128) NOT NULL,
    credential_reference_id BIGINT,
    created_by VARCHAR(128) NOT NULL,
    updated_by VARCHAR(128) NOT NULL,
    status INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    version BIGINT NOT NULL DEFAULT 0,
    CHECK (tenant_id > 0),
    CHECK (organization_id >= 0),
    CHECK (length(trim(implementation_id)) > 0),
    CHECK (status IN (0, 1)),
    FOREIGN KEY (tenant_id, organization_id, credential_reference_id)
        REFERENCES kb_provider_credential_reference(tenant_id, organization_id, id)
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_kb_provider_default_uuid
    ON kb_provider_default (tenant_id, organization_id, uuid);
CREATE UNIQUE INDEX IF NOT EXISTS uk_kb_provider_default_scope
    ON kb_provider_default (tenant_id, organization_id)
    WHERE status = 1;

ALTER TABLE kb_provider_default ENABLE ROW LEVEL SECURITY;
ALTER TABLE kb_provider_default FORCE ROW LEVEL SECURITY;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_policies
        WHERE schemaname = current_schema()
          AND tablename = 'kb_provider_default'
          AND policyname = 'tenant_isolation'
    ) THEN
        CREATE POLICY tenant_isolation ON kb_provider_default
            AS PERMISSIVE FOR ALL TO PUBLIC
            USING (tenant_id = current_setting('app.current_tenant_id', true)::bigint)
            WITH CHECK (tenant_id = current_setting('app.current_tenant_id', true)::bigint);
    END IF;
END $$;

COMMIT;
