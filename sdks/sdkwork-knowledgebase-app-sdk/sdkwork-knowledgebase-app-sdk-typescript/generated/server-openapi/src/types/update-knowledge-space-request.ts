import type { KnowledgeSpaceCategory } from './knowledge-space-category';
import type { KnowledgeSpaceScope } from './knowledge-space-scope';

export interface UpdateKnowledgeSpaceRequest {
  name?: string | null;
  description?: string | null;
  scope?: KnowledgeSpaceScope | null;
  category?: KnowledgeSpaceCategory | null;
}
