-- SDKWork Knowledgebase default content categories.
--
-- The category catalog is an independent tenant/organization-scoped table.
-- These rows are the platform-managed system categories; deployments can still
-- create and maintain custom categories through the space-category CRUD API.

BEGIN;

SELECT set_config('app.current_tenant_id', '100001', true);
SELECT set_config('app.current_organization_id', '0', true);

INSERT INTO kb_space_category (
  id, uuid, tenant_id, organization_id, code, name, description, sort_order,
  is_system, created_by, created_at, updated_at, version
) VALUES
  (535000000000000001, 'e023e707-058b-416e-a05a-11cb467df5b6', 100001, 0, 'general', 'General', 'Default unclassified knowledge base', 0, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000002, '0bf7e7fe-d32d-4ce3-9358-94385ea2a09e', 100001, 0, 'news', 'News', 'News and current-affairs reporting', 10, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000003, '0298901d-5a67-437b-8d86-2b8c7c1c79cb', 100001, 0, 'article', 'Article', 'Articles, features, and essays', 20, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000004, '9e3fa307-ed08-4b7c-b497-8cad205f45c4', 100001, 0, 'blog', 'Blog Post', 'Blog posts and commentary', 30, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000005, '28943d4a-4b84-4676-a6d7-6eb0c92eea1a', 100001, 0, 'report', 'Report', 'Research, business, technical, or case-study reports', 40, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000006, '37fd6c84-7f53-4292-b5ad-a3bdbc3f5227', 100001, 0, 'academic', 'Academic', 'Academic papers, theses, and scholarly output', 50, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000007, '711e4f01-e588-4046-9e49-e7e4e696606d', 100001, 0, 'copywriting', 'Marketing Copy', 'Marketing, advertising, and commercial copy', 60, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000008, 'd7a91359-4be9-4de1-8799-f024c74b33e2', 100001, 0, 'documentation', 'Documentation', 'Product, technical, and reference documentation', 70, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000009, '897df1fd-68b2-4417-ba47-1049a504fe30', 100001, 0, 'guide', 'Guide', 'How-to guides, tutorials, playbooks, and procedures', 80, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000010, '0c88acd0-9daa-414a-b6bf-4b0d5e9c0df1', 100001, 0, 'faq', 'FAQ', 'Frequently asked questions and reusable Q&A', 90, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000011, '5b623e6e-f5fe-4af9-afe4-f6a489cd3470', 100001, 0, 'policy', 'Policy', 'Policies, standards, regulations, and compliance rules', 100, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000012, '623cf433-06f8-4639-83d8-a746f37aa01c', 100001, 0, 'note', 'Note', 'Notes, memos, and meeting minutes', 110, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000013, '3adce3ba-de15-4246-8197-eb03d1738857', 100001, 0, 'novel', 'Novel', 'Novels and long-form fiction', 120, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000014, 'edca716a-a1fd-4a8e-9075-efbba2a4a669', 100001, 0, 'book', 'Book', 'Books, ebooks, and long-form manuscripts', 130, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000015, 'e8479cbf-543a-47f9-bd95-06e1f9aba9d5', 100001, 0, 'script', 'Script', 'Screenplays, scripts, and dramatic dialogue', 140, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0),
  (535000000000000016, '71450de2-c1a0-4a85-8f57-8d066df8fc90', 100001, 0, 'poetry', 'Poetry', 'Poetry and verse', 150, 1, 0, TIMESTAMPTZ '2026-12-27T00:00:00+08:00', TIMESTAMPTZ '2026-12-27T00:00:00+08:00', 0)
ON CONFLICT (tenant_id, organization_id, code) DO UPDATE SET
  name = EXCLUDED.name,
  description = EXCLUDED.description,
  sort_order = EXCLUDED.sort_order,
  is_system = EXCLUDED.is_system,
  updated_at = EXCLUDED.updated_at;

COMMIT;
