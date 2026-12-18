import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';
import type { KnowledgeEngineCapability } from './knowledge-engine-capability';
import type { KnowledgeEngineProviderBinding } from './knowledge-engine-provider-binding';

/** Effective Provider selection for one knowledge space after a switch. */
export interface KnowledgeSpaceProviderSelection {
  spaceId: string;
  knowledgeMode: KnowledgeAgentKnowledgeMode;
  implementationId: string;
  displayName: string;
  binding: KnowledgeEngineProviderBinding | null;
  capabilities: KnowledgeEngineCapability[];
}
