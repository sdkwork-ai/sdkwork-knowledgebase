import type { KnowledgeEngineProviderCatalog } from './knowledge-engine-provider-catalog';

export interface ProviderCatalogRetrieveResponse {
  code: 0;
  data: unknown & { item: KnowledgeEngineProviderCatalog; };
  /** Server-owned request correlation id. */
  traceId: string;
}
