import type { KnowledgeEngineProviderDefault } from './knowledge-engine-provider-default';

export interface ProviderDefaultUpdateResponse {
  code: 0;
  data: unknown & { item: KnowledgeEngineProviderDefault; };
  /** Server-owned request correlation id. */
  traceId: string;
}
