-- sdkwork:migration
-- id: 202612170001_provider_default
-- engine: sqlite
-- module: knowledgebase
-- purpose: Test-fixture mirror of the PostgreSQL tenant/organization-scoped default
--          Knowledge Provider table (0010_provider_default.up.sql, folded into the
--          PostgreSQL baseline). Keeps the SQLite schema reference aligned with it.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: lightweight
-- contract_version: 1.8.0

CREATE TABLE IF NOT EXISTS kb_provider_default (
    id BIGINT NOT NULL,
    uuid TEXT NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    implementation_id TEXT NOT NULL,
    credential_reference_id BIGINT,
    created_by TEXT NOT NULL,
    updated_by TEXT NOT NULL,
    status INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    version BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (id),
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
