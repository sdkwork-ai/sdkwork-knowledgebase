-- SDKWork official agent catalog: content categories for the official writing
-- knowledge spaces, so automation and skills can resolve news, article, book, novel,
-- and copywriting targets by category without requiring a concrete space id.

BEGIN;

SELECT set_config('app.current_tenant_id', '100001', true);

SELECT set_config('app.current_organization_id', '0', true);

UPDATE kb_space
SET category = 'novel'
WHERE id = 533000000000000059
  AND tenant_id = 100001
  AND organization_id = 0;

UPDATE kb_space
SET category = 'book'
WHERE id = 533000000000000060
  AND tenant_id = 100001
  AND organization_id = 0;

UPDATE kb_space
SET category = 'news'
WHERE id = 533000000000000061
  AND tenant_id = 100001
  AND organization_id = 0;

UPDATE kb_space
SET category = 'article'
WHERE id = 533000000000000062
  AND tenant_id = 100001
  AND organization_id = 0;

UPDATE kb_space
SET category = 'copywriting'
WHERE id = 533000000000000063
  AND tenant_id = 100001
  AND organization_id = 0;

COMMIT;
