# Knowledge Space Content Categories

- Status: accepted
- Owner: `knowledgebase-platform`
- Scope: knowledge space creation, space listing, automation/Skill selection, and MCP ingest

## Requirement

Knowledge spaces need an explicit content category so automated writing flows can
save generated content to the right knowledge base without naming a concrete space id.

Supported categories (aligned with schema.org `CreativeWork` subtypes and common
enterprise knowledge-management content types):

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
  accept the category enum; omission defaults to `general`.
- `KnowledgeSpace.category` is returned on app-api, open-api, and backend-api space reads.
- `spaces.list` accepts an optional `category` filter on app-api and open-api and
  returns caller-accessible matches newest-first.
- The official writing knowledge spaces seeded for the agent catalog carry their
  matching categories (`novel`, `book`, `news`, `article`, `copywriting`).
- Skills can list spaces with `category` and, when no `spaceId` is provided, select
  the newest matching category space to save into. `knowledge-article-writing`
  defaults to the `article` category; when no matching space exists it returns
  `not-found` / `knowledge.space_not_found` and writes nothing.
- MCP `knowledge.spaces.list` accepts `category`; MCP
  `knowledge.documents.ingest` accepts either `spaceId` or `category`, selecting the
  newest accessible space in the category when only `category` is provided.
- New categories are added to `KnowledgeSpaceCategory::ALL`, the DB CHECK constraint,
  API contracts, MCP schemas, Skill validators, and the create-space UI together. The
  taxonomy is extensible; future additions should keep those surfaces synchronized.

## Storage

`kb_space.category` is a `VARCHAR(32) NOT NULL DEFAULT 'general'` column with a
CHECK constraint and the `(tenant_id, organization_id, category, status)` index.
Legacy rows are preserved as `general`. Fresh installs receive the column from the
baseline; initialized environments converge through
`database/migrations/postgres/0011_knowledge_space_category.up.sql`.

## Verification

- `cargo test -p sdkwork-knowledgebase-contract`
- `cargo test -p sdkwork-intelligence-knowledgebase-repository-sqlx --test sqlite_fixture_parity`
- `node --test tests/skill-capabilities.test.mjs`
- `pnpm --dir apps/sdkwork-knowledgebase-pc run lint`
- `pnpm api:materialize:check`
