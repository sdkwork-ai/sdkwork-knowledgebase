import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeEngineCapability } from './knowledge-engine-capability';

/** Vendor-neutral descriptor of a registered knowledge engine implementation. */
export interface KnowledgeEngineDescriptor {
  implementationId: string;
  knowledgeMode: KnowledgeAgentKnowledgeMode;
  displayName: string;
  agentProviderId: string;
  native: boolean;
  capabilities: KnowledgeEngineCapability[];
}
