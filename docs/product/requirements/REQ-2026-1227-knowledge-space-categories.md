# Knowledge Space Content Categories

- Status: accepted
- Owner: `knowledgebase-platform`
- Scope: independent category catalog CRUD, knowledge space classification, space listing, automation/Skill selection, and MCP ingest

## Requirement

Knowledge spaces need an explicit content category so automated writing flows can
save generated content to the right knowledge base without naming a concrete space id.
Categories are maintained as independent rows in `kb_space_category` and support full
create/read/update/delete maintenance through the App API; they are not a fixed enum or
a database `CHECK` list.

The built-in system categories seeded for every tenant/organization lane are (aligned
with schema.org `CreativeWork` subtypes and common enterprise knowledge-management
content types):

| Category | Meaning | Industry alignment |
| --- | --- | --- |
| `general` | Default/unclassified knowledge base; legacy rows decode here | Neutral bucket |
| `news` | News and current-affairs reporting | schema.org `NewsArticle` |
| `article` | Articles, features, and essays | schema.org `Article` |
| `blog` | Blog posts and commentary | schema.org `BlogPosting` |
| `report` | Research, business, technical, or case-study reports | schema.org `Report` |
| `academic` | Papers, theses, and scholarly output | schema.org `ScholarlyArticle` / `Thesis` |
| `copywriting` | Marketing, advertising, and commercial copy | Editorial/marketing taxonomy |
| `documentation` | Product, technical, and reference documentation | schema.org `TechArticle` |
| `guide` | How-to guides, tutorials, playbooks, procedures | schema.org `HowTo` |
| `faq` | Frequently asked questions and reusable Q&A | schema.org `FAQPage` |
| `policy` | Policies, standards, regulations, compliance rules | Enterprise KM / governance |
| `note` | Notes, memos, meeting minutes | Knowledge-management notes |
| `novel` | Novels and long-form fiction | Literary/publishing taxonomy |
| `book` | Books, ebooks, and long-form manuscripts | schema.org `Book` / `Manuscript` |
| `script` | Screenplays, scripts, dramatic dialogue | Creative writing taxonomy |
| `poetry` | Poetry and verse | Creative writing taxonomy |

## Contract

- `CreateKnowledgeSpaceRequest.category` and `UpdateKnowledgeSpaceRequest.category`
  accept a category code string; omission defaults to `general`. The server validates
  that the code exists in `kb_space_category` for the caller's organization lane.
- `KnowledgeSpace.category` returns the stable category code on app-api, open-api,
  and backend-api space reads.
- Category catalog CRUD is exposed on app-api as `spaceCategories.list`,
  `spaceCategories.create`, `spaceCategories.retrieve`, `spaceCategories.update`,
  and `spaceCategories.delete` under `/app/v3/api/knowledge/space_categories`.
  Custom categories are created with a unique `code` per lane; `code` is immutable
  after creation. System categories may be renamed, re-described, or reordered, but
  cannot be deleted. A category referenced by any space cannot be deleted. Deleting
  an unreferenced custom category succeeds.
- `spaces.list` accepts an optional `category` filter on app-api and open-api and
  returns caller-accessible matches newest-first.
- The official writing knowledge spaces seeded for the agent catalog carry their
  matching categories (`novel`, `book`, `news`, `article`, `copywriting`).
- Skills can list spaces with `category` and, when no `spaceId` is provided, select
  the newest matching category space to save into. Skill validators accept any
  category code with the maintained `^[a-z][a-z0-9_-]{0,63}$` shape, including custom
  categories. `knowledge-article-writing` defaults to the `article` category; when no
  matching space exists it returns `not-found` / `knowledge.space_not_found` and
  writes nothing.
- MCP `knowledge.spaces.list` accepts `category`; MCP
  `knowledge.documents.ingest` accepts either `spaceId` or `category`, selecting the
  newest accessible space in the category when only `category` is provided. MCP
  category parameters accept arbitrary valid category codes, not a fixed enum.
- The create-space UI loads categories from the catalog API and supports inline
  create/rename/reorder/delete maintenance; built-in default labels remain localized
  by code and custom categories display their server name.

## Storage

`kb_space_category` is an independent, tenant/organization-scoped table
(`id`, `uuid`, `code`, `name`, `description`, `sort_order`, `is_system`,
`created_by`, timestamps, `version`) with unique indexes on `(tenant_id,
organization_id, uuid)` and `(tenant_id, organization_id, code)`, a sort order index,
and `FORCE ROW LEVEL SECURITY` using the same `organization_isolation` policy as its
peer tenant tables. `is_system` is an `INTEGER NOT NULL DEFAULT 0 CHECK (is_system IN
(0, 1))` flag. Default system categories are seeded by
`database/seeds/common/000_knowledge_space_categories.sql` and lazily provisioned per
lane by the category store.

`kb_space.category` is a `VARCHAR(64) NOT NULL DEFAULT 'general'` code column without
a fixed `CHECK` constraint, indexed together with `(tenant_id, organization_id,
category, status)`. Legacy rows are preserved as `general`. Fresh installs receive the
table and column from the baseline; initialized environments converge through
`database/migrations/postgres/0011_knowledge_space_category.up.sql`. The SQLite test
fixture mirrors both through `tests/fixtures/database/sqlite/migrations/
202612270001_knowledge_space_category.up.sql`.

## Verification

- `cargo test -p sdkwork-knowledgebase-contract`
- `cargo test -p sdkwork-intelligence-knowledgebase-service --lib space_category`
- `cargo test -p sdkwork-intelligence-knowledgebase-repository-sqlx --test sqlite_fixture_parity`
- `cargo test -p sdkwork-intelligence-knowledgebase-repository-sqlx --test space_category_store`
- `cargo test -p sdkwork-routes-knowledgebase-app-api --test space_category_routes`
- `node --test tests/skill-capabilities.test.mjs`
- `pnpm --dir apps/sdkwork-knowledgebase-pc run lint`
- `pnpm --dir apps/sdkwork-knowledgebase-pc/packages/sdkwork-knowledgebase-pc-knowledgebase test -- knowledgeSpaceCategoryService`
- `pnpm api:materialize:check`
