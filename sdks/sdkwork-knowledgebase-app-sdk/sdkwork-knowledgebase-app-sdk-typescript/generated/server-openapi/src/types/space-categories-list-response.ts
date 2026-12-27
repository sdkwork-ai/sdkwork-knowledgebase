import type { KnowledgeSpaceCategoryRecord } from './knowledge-space-category-record';
import type { PageInfo } from './page-info';

export interface SpaceCategoriesListResponse {
  code: 0;
  data: unknown & { items: KnowledgeSpaceCategoryRecord[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
