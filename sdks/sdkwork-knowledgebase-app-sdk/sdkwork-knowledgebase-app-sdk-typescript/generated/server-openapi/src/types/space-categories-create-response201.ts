import type { KnowledgeSpaceCategoryRecord } from './knowledge-space-category-record';

export interface SpaceCategoriesCreateResponse201 {
  code: 0;
  data: unknown & { item: KnowledgeSpaceCategoryRecord; };
  /** Server-owned request correlation id. */
  traceId: string;
}
