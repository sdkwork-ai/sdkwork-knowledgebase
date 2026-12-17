import type {
  CreateKnowledgeEngineProviderBindingRequest,
  CreateKnowledgeEngineProviderCredentialReferenceRequest,
  CreateKnowledgeEngineProviderMigrationOperationRequest,
  KnowledgeEngineProviderBinding,
  KnowledgeEngineProviderBindingPage,
  KnowledgeEngineProviderCatalog,
  KnowledgeEngineProviderCredentialReference,
  KnowledgeEngineProviderCredentialReferencePage,
  KnowledgeEngineProviderDefault,
  KnowledgeEngineProviderMigrationOperation,
  KnowledgeEngineProviderMigrationOperationPage,
  PageInfo,
  RotateKnowledgeEngineProviderCredentialReferenceRequest,
  SdkworkKnowledgebaseBackendClient,
  UpdateKnowledgeEngineProviderBindingRequest,
  UpdateKnowledgeEngineProviderDefaultRequest,
} from '@sdkwork/knowledgebase-backend-sdk';
import type {
  ProviderAdminCursorPage,
  ProviderAdminServicePort,
  ProviderAdminSpace,
} from './providerAdminModel';

const PAGE_SIZE = 20;

function normalizePage<T>(page: { items: T[]; pageInfo: PageInfo }): ProviderAdminCursorPage<T> {
  return {
    items: page.items,
    nextCursor: page.pageInfo.nextCursor ?? undefined,
    hasMore: page.pageInfo.hasMore === true || Boolean(page.pageInfo.nextCursor),
  };
}

function readStringField(record: Record<string, unknown>, key: string): string {
  const value = record[key];
  return value == null ? '' : String(value);
}

/**
 * Provider administration transport over the generated Knowledgebase backend
 * SDK. Hosts supply the client resolver so session, base URL, and auth remain
 * owned by the hosting application.
 */
export class ProviderAdminService implements ProviderAdminServicePort {
  constructor(private readonly resolveClient: () => SdkworkKnowledgebaseBackendClient) {}

  async listSpaces(cursor?: string): Promise<ProviderAdminCursorPage<ProviderAdminSpace>> {
    const payload = await this.resolveClient().knowledge.spaces.list({ cursor, pageSize: PAGE_SIZE });
    const pageInfo = (payload.pageInfo ?? {}) as PageInfo;
    return {
      items: (payload.items ?? []).map((item) => {
        const record = item as unknown as Record<string, unknown>;
        return {
          id: readStringField(record, 'id'),
          name: readStringField(record, 'name'),
          knowledgeMode: readStringField(record, 'knowledgeMode'),
        };
      }),
      nextCursor: pageInfo.nextCursor ?? undefined,
      hasMore: pageInfo.hasMore === true || Boolean(pageInfo.nextCursor),
    };
  }

  async listCredentials(cursor?: string): Promise<ProviderAdminCursorPage<KnowledgeEngineProviderCredentialReference>> {
    const page: KnowledgeEngineProviderCredentialReferencePage = await this.resolveClient()
      .knowledge.providerCredentialReferences.list({ cursor, pageSize: PAGE_SIZE });
    return normalizePage(page);
  }

  async createCredential(
    request: CreateKnowledgeEngineProviderCredentialReferenceRequest,
  ): Promise<KnowledgeEngineProviderCredentialReference> {
    return this.resolveClient().knowledge.providerCredentialReferences.create(request);
  }

  async rotateCredential(
    id: string,
    request: RotateKnowledgeEngineProviderCredentialReferenceRequest,
  ): Promise<void> {
    await this.resolveClient().knowledge.providerCredentialReferences.rotate(id, request);
  }

  async revokeCredential(id: string, expectedVersion: string): Promise<void> {
    await this.resolveClient().knowledge.providerCredentialReferences.revoke(id, { expectedVersion });
  }

  async listBindings(spaceId: string, cursor?: string): Promise<ProviderAdminCursorPage<KnowledgeEngineProviderBinding>> {
    const page: KnowledgeEngineProviderBindingPage = await this.resolveClient()
      .knowledge.spaces.providerBindings.list(spaceId, { cursor, pageSize: PAGE_SIZE });
    return normalizePage(page);
  }

  async createBinding(
    spaceId: string,
    request: CreateKnowledgeEngineProviderBindingRequest,
  ): Promise<KnowledgeEngineProviderBinding> {
    return this.resolveClient().knowledge.spaces.providerBindings.create(spaceId, request);
  }

  async updateBinding(
    spaceId: string,
    bindingId: string,
    request: UpdateKnowledgeEngineProviderBindingRequest,
  ): Promise<KnowledgeEngineProviderBinding> {
    return this.resolveClient().knowledge.spaces.providerBindings.update(spaceId, bindingId, request);
  }

  async testBinding(spaceId: string, binding: KnowledgeEngineProviderBinding): Promise<void> {
    await this.resolveClient().knowledge.spaces.providerBindings.test(
      spaceId,
      binding.id,
      { expectedVersion: binding.version },
    );
  }

  async activateBinding(spaceId: string, binding: KnowledgeEngineProviderBinding): Promise<void> {
    await this.resolveClient().knowledge.spaces.providerBindings.activate(
      spaceId,
      binding.id,
      { expectedVersion: binding.version },
    );
  }

  async disableBinding(spaceId: string, binding: KnowledgeEngineProviderBinding): Promise<void> {
    await this.resolveClient().knowledge.spaces.providerBindings.disable(
      spaceId,
      binding.id,
      { expectedVersion: binding.version },
    );
  }

  async listMigrations(
    spaceId: string,
    cursor?: string,
  ): Promise<ProviderAdminCursorPage<KnowledgeEngineProviderMigrationOperation>> {
    const page: KnowledgeEngineProviderMigrationOperationPage = await this.resolveClient()
      .knowledge.spaces.providerMigrations.list(spaceId, { cursor, pageSize: PAGE_SIZE });
    return normalizePage(page);
  }

  async createMigration(
    spaceId: string,
    request: CreateKnowledgeEngineProviderMigrationOperationRequest,
  ): Promise<KnowledgeEngineProviderMigrationOperation> {
    return this.resolveClient().knowledge.spaces.providerMigrations.create(spaceId, request);
  }

  async rollbackMigration(
    spaceId: string,
    migration: KnowledgeEngineProviderMigrationOperation,
  ): Promise<void> {
    await this.resolveClient().knowledge.spaces.providerMigrations.rollback(
      spaceId,
      migration.id,
      { expectedVersion: migration.version },
    );
  }

  async getProviderDefault(): Promise<KnowledgeEngineProviderDefault> {
    return this.resolveClient().knowledge.providerDefault.retrieve();
  }

  async getProviderCatalog(): Promise<KnowledgeEngineProviderCatalog> {
    return this.resolveClient().knowledge.providerCatalog.retrieve();
  }

  async updateProviderDefault(
    request: UpdateKnowledgeEngineProviderDefaultRequest,
  ): Promise<KnowledgeEngineProviderDefault> {
    return this.resolveClient().knowledge.providerDefault.update(request);
  }
}
