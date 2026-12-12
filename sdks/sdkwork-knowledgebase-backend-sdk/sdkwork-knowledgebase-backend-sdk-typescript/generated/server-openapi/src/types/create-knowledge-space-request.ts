import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface CreateKnowledgeSpaceRequest {
  name: string;
  description?: string | null;
  scope?: KnowledgeSpaceScope;
}
