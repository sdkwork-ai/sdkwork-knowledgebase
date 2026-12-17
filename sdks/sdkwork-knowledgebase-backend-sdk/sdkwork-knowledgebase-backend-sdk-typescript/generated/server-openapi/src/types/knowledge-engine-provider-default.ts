import type { KnowledgeAgentKnowledgeMode } from './knowledge-agent-knowledge-mode';

/** Tenant/organization-scoped default knowledge Provider preference. */
export interface KnowledgeEngineProviderDefault {
  implementationId: string;
  knowledgeMode: KnowledgeAgentKnowledgeMode;
  credentialReferenceId?: string | null;
  /** False when this is the built-in OKF fallback rather than a persisted default. */
  configured: boolean;
  updatedBy?: string | null;
  updatedAt?: string | null;
  version: string;
}
