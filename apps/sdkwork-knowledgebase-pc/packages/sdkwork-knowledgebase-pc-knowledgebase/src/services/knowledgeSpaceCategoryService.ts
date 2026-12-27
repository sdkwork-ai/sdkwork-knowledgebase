import {
  getKnowledgebaseAppSdkClient,
  type CreateKnowledgeSpaceCategoryRequest,
  type KnowledgeSpaceCategoryRecord,
  type UpdateKnowledgeSpaceCategoryRequest,
} from 'sdkwork-knowledgebase-pc-core';
import { normalizeSdkWorkListPage } from './sdkWorkListPage';

export type KnowledgeSpaceCategoryUi = KnowledgeSpaceCategoryRecord;

const MAX_CATEGORY_SCAN_PAGES = 20;

/**
 * Loads every category definition maintained in `kb_space_category` for the
 * current organization lane, ordered by `sortOrder`.
 */
export async function listKnowledgeSpaceCategories(): Promise<KnowledgeSpaceCategoryUi[]> {
  const client = getKnowledgebaseAppSdkClient().client;
  const items: KnowledgeSpaceCategoryUi[] = [];
  let cursor: string | undefined;
  let scannedPages = 0;

  do {
    scannedPages += 1;
    if (scannedPages > MAX_CATEGORY_SCAN_PAGES) {
      break;
    }
    const page = normalizeSdkWorkListPage<KnowledgeSpaceCategoryUi>(
      await client.knowledge.spaceCategories.list({
        ...(cursor !== undefined ? { cursor } : {}),
        pageSize: 200,
      }),
    );
    items.push(...page.items);
    cursor = page.hasMore && page.nextCursor ? page.nextCursor : undefined;
  } while (cursor);

  const sorted = [...items].sort((left, right) => {
    if (left.sortOrder !== right.sortOrder) {
      return left.sortOrder - right.sortOrder;
    }
    return left.code.localeCompare(right.code);
  });
  return sorted;
}

export async function createKnowledgeSpaceCategory(
  request: CreateKnowledgeSpaceCategoryRequest,
): Promise<KnowledgeSpaceCategoryUi> {
  const client = getKnowledgebaseAppSdkClient().client;
  return client.knowledge.spaceCategories.create(request);
}

export async function updateKnowledgeSpaceCategory(
  categoryId: string,
  request: UpdateKnowledgeSpaceCategoryRequest,
): Promise<KnowledgeSpaceCategoryUi> {
  const client = getKnowledgebaseAppSdkClient().client;
  return client.knowledge.spaceCategories.update(categoryId, request);
}

export async function deleteKnowledgeSpaceCategory(categoryId: string): Promise<void> {
  const client = getKnowledgebaseAppSdkClient().client;
  await client.knowledge.spaceCategories.delete(categoryId);
}

/**
 * Fallback labels used before the dynamic catalog loads or when the category
 * API is unavailable. Custom categories always display their server name.
 */
export const DEFAULT_SPACE_CATEGORY_CODES = [
  'general',
  'news',
  'article',
  'blog',
  'report',
  'academic',
  'copywriting',
  'documentation',
  'guide',
  'faq',
  'policy',
  'note',
  'novel',
  'book',
  'script',
  'poetry',
] as const;

export function spaceCategoryLabelKey(code: string): string {
  const normalized = code.trim().toLowerCase();
  const capitalized = normalized
    .split(/[-_]+/u)
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join('');
  return `category${capitalized}`;
}
