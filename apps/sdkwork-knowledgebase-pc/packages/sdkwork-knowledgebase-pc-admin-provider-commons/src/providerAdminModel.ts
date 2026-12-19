import type {
  CreateKnowledgeEngineProviderBindingRequest,
  CreateKnowledgeEngineProviderCredentialReferenceRequest,
  CreateKnowledgeEngineProviderMigrationOperationRequest,
  KnowledgeEngineProviderBinding,
  KnowledgeEngineProviderCatalog,
  KnowledgeEngineProviderCredentialReference,
  KnowledgeEngineProviderDefault,
  KnowledgeEngineProviderMigrationOperation,
  RotateKnowledgeEngineProviderCredentialReferenceRequest,
  UpdateKnowledgeEngineProviderBindingRequest,
  UpdateKnowledgeEngineProviderDefaultRequest,
} from '@sdkwork/knowledgebase-backend-sdk';

export type {
  CreateKnowledgeEngineProviderBindingRequest,
  CreateKnowledgeEngineProviderCredentialReferenceRequest,
  CreateKnowledgeEngineProviderMigrationOperationRequest,
  KnowledgeEngineDescriptor,
  KnowledgeEngineProviderBinding,
  KnowledgeEngineProviderCatalog,
  KnowledgeEngineProviderCredentialReference,
  KnowledgeEngineProviderDefault,
  KnowledgeEngineProviderMigrationOperation,
  RotateKnowledgeEngineProviderCredentialReferenceRequest,
  UpdateKnowledgeEngineProviderBindingRequest,
  UpdateKnowledgeEngineProviderDefaultRequest,
} from '@sdkwork/knowledgebase-backend-sdk';

export interface ProviderAdminSpace {
  id: string;
  name: string;
  knowledgeMode: string;
}

export interface ProviderAdminCursorPage<T> {
  items: T[];
  nextCursor?: string;
  hasMore: boolean;
}

export interface ProviderBindingActions {
  canUpdate: boolean;
  canTest: boolean;
  canActivate: boolean;
  canDisable: boolean;
}

/**
 * Host-injected Provider administration transport.
 *
 * Knowledgebase supplies its composed backend SDK client; CloudRouter supplies
 * the same generated backend SDK client bound to its own gateway session. The
 * UI never constructs a client or reads credentials.
 */
export interface ProviderAdminServicePort {
  listSpaces(cursor?: string): Promise<ProviderAdminCursorPage<ProviderAdminSpace>>;
  listCredentials(cursor?: string): Promise<ProviderAdminCursorPage<KnowledgeEngineProviderCredentialReference>>;
  createCredential(request: CreateKnowledgeEngineProviderCredentialReferenceRequest): Promise<KnowledgeEngineProviderCredentialReference>;
  rotateCredential(id: string, request: RotateKnowledgeEngineProviderCredentialReferenceRequest): Promise<void>;
  revokeCredential(id: string, expectedVersion: string): Promise<void>;
  listBindings(spaceId: string, cursor?: string): Promise<ProviderAdminCursorPage<KnowledgeEngineProviderBinding>>;
  createBinding(spaceId: string, request: CreateKnowledgeEngineProviderBindingRequest): Promise<KnowledgeEngineProviderBinding>;
  updateBinding(spaceId: string, bindingId: string, request: UpdateKnowledgeEngineProviderBindingRequest): Promise<KnowledgeEngineProviderBinding>;
  testBinding(spaceId: string, binding: KnowledgeEngineProviderBinding): Promise<void>;
  activateBinding(spaceId: string, binding: KnowledgeEngineProviderBinding): Promise<void>;
  disableBinding(spaceId: string, binding: KnowledgeEngineProviderBinding): Promise<void>;
  listMigrations(spaceId: string, cursor?: string): Promise<ProviderAdminCursorPage<KnowledgeEngineProviderMigrationOperation>>;
  createMigration(spaceId: string, request: CreateKnowledgeEngineProviderMigrationOperationRequest): Promise<KnowledgeEngineProviderMigrationOperation>;
  rollbackMigration(spaceId: string, migration: KnowledgeEngineProviderMigrationOperation): Promise<void>;
  getProviderDefault(): Promise<KnowledgeEngineProviderDefault>;
  getProviderCatalog(): Promise<KnowledgeEngineProviderCatalog>;
  updateProviderDefault(request: UpdateKnowledgeEngineProviderDefaultRequest): Promise<KnowledgeEngineProviderDefault>;
}

export function providerBindingActions(binding: KnowledgeEngineProviderBinding): ProviderBindingActions {
  const capabilities = new Set(binding.capabilitySnapshot);
  return {
    canUpdate: binding.lifecycleState === 'draft',
    canTest: ['draft', 'failed', 'degraded'].includes(binding.lifecycleState),
    canActivate: binding.lifecycleState === 'testing'
      && capabilities.has('health')
      && capabilities.has('search'),
    canDisable: binding.lifecycleState !== 'disabled',
  };
}
