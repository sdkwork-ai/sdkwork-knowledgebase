import type { KnowledgeEngineDescriptor } from './knowledge-engine-descriptor';

/** Registered knowledge Provider implementations in the current runtime. */
export interface KnowledgeEngineProviderCatalog {
  providers: KnowledgeEngineDescriptor[];
}
