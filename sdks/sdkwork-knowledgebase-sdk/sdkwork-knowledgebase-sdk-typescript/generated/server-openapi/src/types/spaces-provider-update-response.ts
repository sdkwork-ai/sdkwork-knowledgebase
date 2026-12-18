import type { KnowledgeSpaceProviderSelection } from './knowledge-space-provider-selection';

export interface SpacesProviderUpdateResponse {
  code: 0;
  data: unknown & { item: KnowledgeSpaceProviderSelection; };
  /** Server-owned request correlation id. */
  traceId: string;
}
