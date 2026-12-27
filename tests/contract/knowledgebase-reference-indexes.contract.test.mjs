#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(path.join(ROOT, 'database/ddl/baseline/postgres/0001_knowledgebase_baseline.sql'), 'utf8');
const up = readFileSync(path.join(ROOT, 'database/migrations/postgres/0012_knowledgebase_reference_indexes.up.sql'), 'utf8');
const down = readFileSync(path.join(ROOT, 'database/migrations/postgres/0012_knowledgebase_reference_indexes.down.sql'), 'utf8');
const expected = ["idx_kb_space_context_binding_space_id","idx_kb_group_knowledge_space_event_inbox_tenant_id_org_16837eea","idx_kb_market_listing_space_id","idx_kb_market_subscription_listing_id","idx_kb_site_publication_tenant_id_organization_id_space_id","idx_kb_source_file_projection_tenant_id_organization_i_f184cb2b","idx_kb_source_file_rendition_tenant_id_organization_id_d9141a18","idx_kb_provider_binding_tenant_id_organization_id_cred_379252e0","idx_kb_provider_default_tenant_id_organization_id_cred_a1d30caa","idx_kb_provider_migration_operation_tenant_id_organiza_d8daba0c","idx_kb_provider_migration_operation_tenant_id_organiza_9ff58ff2"];
for (const name of expected) {
  assert.ok(name.length <= 63, `index name too long: ${name}`);
  assert.ok(baseline.includes(`CREATE INDEX IF NOT EXISTS ${name}`), `baseline missing ${name}`);
  assert.ok(up.includes(`CREATE INDEX CONCURRENTLY IF NOT EXISTS ${name}`), `up missing ${name}`);
  assert.ok(down.includes(`DROP INDEX CONCURRENTLY IF EXISTS ${name}`), `down missing ${name}`);
}
process.stdout.write('knowledgebase-reference-indexes.contract.test.mjs passed (' + expected.length + ' indexes)\n');
