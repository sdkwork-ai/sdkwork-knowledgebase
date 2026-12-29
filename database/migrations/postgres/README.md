# migrations/postgres

Pre-launch the knowledgebase schema is consolidated on the single greenfield
baseline: `database/ddl/baseline/postgres/0001_knowledgebase_baseline.sql`.
All post-baseline migrations (group knowledge spaces, ingestion leases,
provider bindings, live wiki publication, organization isolation, outbox
claim fencing/retry backoff, audit scope indexes, agent-profile ownership) are
folded into the baseline. Shared development schemas converge by resetting the
module state to the baseline.

Ordered corrections for already-initialized environments:

- `0001_organization_id_not_null.up.sql` — backfill organization_id and set
  NOT NULL/DEFAULT on every scoped table.
- `0002_tenant_quota_usage_counters.up.sql` — exact tenant quota usage
  counters (`kb_tenant_quota_usage`) maintained by `kb_document` /
  `kb_drive_object_ref` row triggers, with a one-time idempotent backfill.
  Quota enforcement reads the counter row (O(1)) instead of running full
  COUNT/SUM aggregate scans inside the advisory-locked write transaction.
  The same contract is folded into the baseline, so fresh installs receive
  it during baseline initialization and this migration is a no-op there.
- `0003_agent_profile_owner.up.sql` — add `kb_agent_profile.created_by` so a
  profile with no enabled space binding still has an object-level owner. The
  column is folded into the baseline `CREATE TABLE`, so fresh installs receive
  it during baseline initialization and the idempotent `ALTER` is a no-op there.
  No index is added: authorization loads the profile by its scoped primary key
  and compares the owner in memory.
- `0004_query_indexes.up.sql` — add the space document keyset index
  `(tenant_id, organization_id, space_id, status, id)`, the post-ingest
  embedding backlog index
  `(tenant_id, organization_id, status, index_state, updated_at, id)`, and a
  Wiki source-claim partial index keyed by publication. The same indexes are
  folded into the baseline, so fresh installs receive them during baseline
  initialization and the idempotent `CREATE INDEX` statements are no-ops there.
- `0005_timestamptz_normalization.up.sql` — convert every `kb_*` business
  instant from `TIMESTAMP` to `TIMESTAMPTZ`, interpreting existing UTC values
  with `AT TIME ZONE 'UTC'`. The baseline is normalized in the same change, so
  fresh installs create `TIMESTAMPTZ` columns and the idempotent DO block is a
  no-op there.
- `0006_document_metadata_gin.up.sql` — add the `jsonb_path_ops` GIN index on
  `kb_document.metadata` so retrieval metadata filters use
  `metadata @> jsonb_build_object(key, value)` instead of an unindexable
  `->>` expression. Folded into the baseline, so fresh installs receive it.
- `0007_audit_retention_legal_hold.up.sql` — add subject-scoped legal holds
  (`kb_audit_legal_hold`) and the `(tenant_id, organization_id, created_at, id)`
  purge index. Held actors/resources are skipped by the batched retention delete.
- `0008_knowledge_space_creator.up.sql` — add `kb_space.created_by` so a knowledge
  space always carries an object-level owner instead of depending only on the
  separately projected Drive ACL. The column is folded into the baseline
  `CREATE TABLE`, so fresh installs receive it during baseline initialization and
  the idempotent `ALTER` is a no-op there. The backfill derives the owner of a
  legacy row from the creation-time actor already stored on its active
  `kb_site_publication` row; the `NO FORCE ROW LEVEL SECURITY` window inside the
  migration transaction exists only so that backfill can reach every scope. No
  index is added: authorization loads the space by its scoped primary key and
  compares the owner in memory.
- `0009_knowledge_space_scope.up.sql` — add `kb_space.scope` classifying every space
  as `personal`, `team`, `public`, or `enterprise`, with the
  `(tenant_id, organization_id, scope, status)` index backing the server-side scope
  filter on space listing. The column and index are folded into the baseline, so
  fresh installs receive them during baseline initialization and the idempotent
  `ALTER`/`CREATE INDEX` are no-ops there. The backfill assigns `team` to
  organization-scoped rows with no recorded creator and leaves creator-owned rows
  at the `personal` default; `public`/`enterprise` are assigned only explicitly
  through the create/update contract.
- `0010_provider_default.up.sql` — add the tenant/organization-scoped
  `kb_provider_default` singleton that stores the configured default knowledge
  Provider implementation and optional credential reference. The table is folded
  into the baseline, so fresh installs receive it during baseline initialization
  and the idempotent `CREATE` statements are no-ops there.
- `0011_knowledge_space_category.up.sql` — add the independent
  tenant/organization-scoped `kb_space_category` catalog with `code`, `name`, `description`,
  `sort_order`, and `is_system` maintenance columns, unique `(tenant_id, organization_id,
  code)` and UUID indexes, a sort index, and `FORCE ROW LEVEL SECURITY` with the standard
  `organization_isolation` policy. Add `kb_space.category VARCHAR(64) NOT NULL DEFAULT
  'general'` without a fixed CHECK list, plus the `(tenant_id, organization_id, category,
  status)` index backing the server-side filter used by automation and skills. Default
  system categories are seeded idempotently by
  `database/seeds/common/000_knowledge_space_categories.sql`, while the category CRUD
  service and store provision and maintain rows per lane. The table, policy, column, and
  indexes are folded into the baseline, so fresh installs receive them during baseline
  initialization and the idempotent `CREATE`/`ALTER` statements are no-ops there.
- `0013_knowledge_space_icon.up.sql` — add `kb_space.icon VARCHAR(64)` for the
  short knowledge-base avatar/icon glyph. The column is folded into the baseline,
  so fresh installs receive it from the baseline and the idempotent `ALTER` is a
  no-op there.
