import { backendApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { AnonymizeKnowledgeAuditSubjectRequest, AnonymizeKnowledgeAuditSubjectResult, CreateKnowledgeAuditLegalHoldRequest, CreateKnowledgeEngineProviderBindingRequest, CreateKnowledgeEngineProviderCredentialReferenceRequest, CreateKnowledgeEngineProviderMigrationOperationRequest, CreateKnowledgeSourceRequest, CreateKnowledgeSpaceRequest, ExportKnowledgeAuditEventsRequest, GroupKnowledgebaseLaunchCapability, IngestionJob, KnowledgeAuditEventExport, KnowledgeAuditLegalHoldItem, KnowledgeAuditLegalHoldReleaseCommand, KnowledgeBrowserListData, KnowledgeBrowserView, KnowledgeDocumentContent, KnowledgeEngineProviderBinding, KnowledgeEngineProviderBindingPage, KnowledgeEngineProviderBindingState, KnowledgeEngineProviderCatalog, KnowledgeEngineProviderCredentialReference, KnowledgeEngineProviderCredentialReferencePage, KnowledgeEngineProviderCredentialRotationState, KnowledgeEngineProviderDefault, KnowledgeEngineProviderMigrationOperation, KnowledgeEngineProviderMigrationOperationPage, KnowledgeEngineProviderMigrationState, KnowledgeIndex, KnowledgeIndexRequest, KnowledgeOkfBundleFile, KnowledgeOkfProfileRequest, KnowledgeProviderHealth, KnowledgeRetrievalProfile, KnowledgeRetrievalProfileRequest, KnowledgeRetrievalTrace, KnowledgeSource, KnowledgeSpace, KnowledgeSpaceMember, KnowledgeSpaceScope, KnowledgeTenantStatus, OkfBundleExportRequest, OkfBundleImportRequest, OkfBundleImportResult, OkfBundleIndexRebuildRequest, OkfCandidateResult, OkfCandidateReviewRequest, OkfCompileJobRequest, OkfConceptPublishRequest, OkfLogEntry, OkfQualityRun, OkfQualityRunRequest, PageInfo, ProviderBindingVersionCommandRequest, ProviderMigrationVersionCommandRequest, RevokeKnowledgeEngineProviderCredentialReferenceRequest, RotateKnowledgeEngineProviderCredentialReferenceRequest, SdkWorkCommandData, UpdateKnowledgeEngineProviderBindingRequest, UpdateKnowledgeEngineProviderDefaultRequest } from '../types';


export class KnowledgeDocumentsContentApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve authoritative knowledge document content */
  async list(documentId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeDocumentContent> {
    return this.client.request<KnowledgeDocumentContent>(backendApiPath(`/knowledge/documents/${serializePathParameter(documentId, { name: 'documentId', style: 'simple', explode: false })}/content`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeDocumentsApi {
  public readonly content: KnowledgeDocumentsContentApi;

  constructor(client: HttpClient) {
    this.content = new KnowledgeDocumentsContentApi(client);
  }

}

export class KnowledgeProviderCatalogApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve registered knowledge Provider implementations */
  async retrieve(requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderCatalog> {
    return this.client.request<KnowledgeEngineProviderCatalog>(backendApiPath(`/knowledge/provider_catalog`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeProviderDefaultApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve the default knowledge Provider */
  async retrieve(requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderDefault> {
    return this.client.request<KnowledgeEngineProviderDefault>(backendApiPath(`/knowledge/provider_default`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update the default knowledge Provider */
  async update(body: UpdateKnowledgeEngineProviderDefaultRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderDefault> {
    return this.client.request<KnowledgeEngineProviderDefault>(backendApiPath(`/knowledge/provider_default`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeTenantsCurrentApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve current tenant knowledgebase status */
  async list(requestOptions?: ApiRequestOptions): Promise<KnowledgeTenantStatus> {
    return this.client.request<KnowledgeTenantStatus>(backendApiPath(`/knowledge/tenants/current`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeTenantsApi {
  public readonly current: KnowledgeTenantsCurrentApi;

  constructor(client: HttpClient) {
    this.current = new KnowledgeTenantsCurrentApi(client);
  }

}

export interface KnowledgeSpacesBrowserListParams {
  view: KnowledgeBrowserView;
  parentId?: string | null;
  cursor?: string | null;
  pageSize?: number;
}

export class KnowledgeSpacesBrowserApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List knowledge browser view */
  async list(spaceId: string, params: KnowledgeSpacesBrowserListParams, requestOptions?: ApiRequestOptions): Promise<KnowledgeBrowserListData> {
    const query = buildQueryString([
      { name: 'view', value: params.view, style: 'form', explode: true, allowReserved: false },
      { name: 'parent_id', value: params.parentId, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<KnowledgeBrowserListData>(appendQueryString(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/browser`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export interface KnowledgeSpacesProviderMigrationsListParams {
  operationState?: KnowledgeEngineProviderMigrationState;
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeSpacesProviderMigrationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List Provider migration operations for a knowledge space */
  async list(spaceId: string, params?: KnowledgeSpacesProviderMigrationsListParams, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderMigrationOperationPage> {
    const query = buildQueryString([
      { name: 'operation_state', value: params?.operationState, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<KnowledgeEngineProviderMigrationOperationPage>(appendQueryString(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_migrations`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create a recoverable Provider migration operation */
  async create(spaceId: string, body: CreateKnowledgeEngineProviderMigrationOperationRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderMigrationOperation> {
    return this.client.request<KnowledgeEngineProviderMigrationOperation>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_migrations`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve a Provider migration operation */
  async retrieve(spaceId: string, migrationOperationId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderMigrationOperation> {
    return this.client.request<KnowledgeEngineProviderMigrationOperation>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_migrations/${serializePathParameter(migrationOperationId, { name: 'migrationOperationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Request rollback of a Provider migration operation */
  async rollback(spaceId: string, migrationOperationId: string, body: ProviderMigrationVersionCommandRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_migrations/${serializePathParameter(migrationOperationId, { name: 'migrationOperationId', style: 'simple', explode: false })}/rollback`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export interface KnowledgeSpacesProviderBindingsListParams {
  lifecycleState?: KnowledgeEngineProviderBindingState;
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeSpacesProviderBindingsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List Provider bindings for a knowledge space */
  async list(spaceId: string, params?: KnowledgeSpacesProviderBindingsListParams, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderBindingPage> {
    const query = buildQueryString([
      { name: 'lifecycle_state', value: params?.lifecycleState, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<KnowledgeEngineProviderBindingPage>(appendQueryString(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create a Provider binding for a knowledge space */
  async create(spaceId: string, body: CreateKnowledgeEngineProviderBindingRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderBinding> {
    return this.client.request<KnowledgeEngineProviderBinding>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve a Provider binding */
  async retrieve(spaceId: string, bindingId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderBinding> {
    return this.client.request<KnowledgeEngineProviderBinding>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings/${serializePathParameter(bindingId, { name: 'bindingId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update a draft Provider binding */
  async update(spaceId: string, bindingId: string, body: UpdateKnowledgeEngineProviderBindingRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderBinding> {
    return this.client.request<KnowledgeEngineProviderBinding>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings/${serializePathParameter(bindingId, { name: 'bindingId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Activate a Provider binding */
  async activate(spaceId: string, bindingId: string, body: ProviderBindingVersionCommandRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings/${serializePathParameter(bindingId, { name: 'bindingId', style: 'simple', explode: false })}/activate`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }

/** Disable a Provider binding */
  async disable(spaceId: string, bindingId: string, body: ProviderBindingVersionCommandRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings/${serializePathParameter(bindingId, { name: 'bindingId', style: 'simple', explode: false })}/disable`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }

/** Test a Provider binding */
  async test(spaceId: string, bindingId: string, body: ProviderBindingVersionCommandRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/provider_bindings/${serializePathParameter(bindingId, { name: 'bindingId', style: 'simple', explode: false })}/test`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export interface KnowledgeSpacesMembersListParams {
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeSpacesMembersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List knowledge space members */
  async list(spaceId: string, params?: KnowledgeSpacesMembersListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeSpaceMember[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeSpaceMember[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}/members`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export interface KnowledgeSpacesListParams {
  cursor?: string;
  pageSize?: number;
  scope?: KnowledgeSpaceScope;
}

export class KnowledgeSpacesApi {
  private client: HttpClient;
  public readonly members: KnowledgeSpacesMembersApi;
  public readonly providerBindings: KnowledgeSpacesProviderBindingsApi;
  public readonly providerMigrations: KnowledgeSpacesProviderMigrationsApi;
  public readonly browser: KnowledgeSpacesBrowserApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.members = new KnowledgeSpacesMembersApi(client);
    this.providerBindings = new KnowledgeSpacesProviderBindingsApi(client);
    this.providerMigrations = new KnowledgeSpacesProviderMigrationsApi(client);
    this.browser = new KnowledgeSpacesBrowserApi(client);
  }


/** Create a knowledge space */
  async create(body: CreateKnowledgeSpaceRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeSpace> {
    return this.client.request<KnowledgeSpace>(backendApiPath(`/knowledge/spaces`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** List knowledge spaces */
  async list(params?: KnowledgeSpacesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeSpace[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'scope', value: params?.scope, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeSpace[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/spaces`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Retrieve a knowledge space */
  async retrieve(spaceId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeSpace> {
    return this.client.request<KnowledgeSpace>(backendApiPath(`/knowledge/spaces/${serializePathParameter(spaceId, { name: 'spaceId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface KnowledgeSourcesListParams {
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeSourcesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List knowledge sources */
  async list(params?: KnowledgeSourcesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeSource[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeSource[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/sources`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create a knowledge source */
  async create(body: CreateKnowledgeSourceRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeSource> {
    return this.client.request<KnowledgeSource>(backendApiPath(`/knowledge/sources`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface KnowledgeRetrievalTracesListParams {
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeRetrievalTracesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List retrieval traces */
  async list(params?: KnowledgeRetrievalTracesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeRetrievalTrace[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeRetrievalTrace[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/retrieval_traces`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Retrieve a retrieval trace */
  async retrieve(traceId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeRetrievalTrace> {
    return this.client.request<KnowledgeRetrievalTrace>(backendApiPath(`/knowledge/retrieval_traces/${serializePathParameter(traceId, { name: 'traceId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeRetrievalProfilesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create a retrieval profile */
  async create(body: KnowledgeRetrievalProfileRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeRetrievalProfile> {
    return this.client.request<KnowledgeRetrievalProfile>(backendApiPath(`/knowledge/retrieval_profiles`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve a retrieval profile */
  async retrieve(profileId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeRetrievalProfile> {
    return this.client.request<KnowledgeRetrievalProfile>(backendApiPath(`/knowledge/retrieval_profiles/${serializePathParameter(profileId, { name: 'profileId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update a retrieval profile */
  async update(profileId: string, body: KnowledgeRetrievalProfileRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeRetrievalProfile> {
    return this.client.request<KnowledgeRetrievalProfile>(backendApiPath(`/knowledge/retrieval_profiles/${serializePathParameter(profileId, { name: 'profileId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeProviderHealthApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve provider health status */
  async list(requestOptions?: ApiRequestOptions): Promise<KnowledgeProviderHealth> {
    return this.client.request<KnowledgeProviderHealth>(backendApiPath(`/knowledge/provider_health`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface KnowledgeProviderCredentialReferencesListParams {
  implementationId?: string;
  rotationState?: KnowledgeEngineProviderCredentialRotationState;
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeProviderCredentialReferencesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List Provider credential references */
  async list(params?: KnowledgeProviderCredentialReferencesListParams, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderCredentialReferencePage> {
    const query = buildQueryString([
      { name: 'implementation_id', value: params?.implementationId, style: 'form', explode: true, allowReserved: false },
      { name: 'rotation_state', value: params?.rotationState, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<KnowledgeEngineProviderCredentialReferencePage>(appendQueryString(backendApiPath(`/knowledge/provider_credential_references`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create a Provider credential reference */
  async create(body: CreateKnowledgeEngineProviderCredentialReferenceRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderCredentialReference> {
    return this.client.request<KnowledgeEngineProviderCredentialReference>(backendApiPath(`/knowledge/provider_credential_references`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve a Provider credential reference */
  async retrieve(credentialReferenceId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeEngineProviderCredentialReference> {
    return this.client.request<KnowledgeEngineProviderCredentialReference>(backendApiPath(`/knowledge/provider_credential_references/${serializePathParameter(credentialReferenceId, { name: 'credentialReferenceId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Revoke a Provider credential reference */
  async revoke(credentialReferenceId: string, body: RevokeKnowledgeEngineProviderCredentialReferenceRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/provider_credential_references/${serializePathParameter(credentialReferenceId, { name: 'credentialReferenceId', style: 'simple', explode: false })}/revoke`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }

/** Rotate a Provider credential reference */
  async rotate(credentialReferenceId: string, body: RotateKnowledgeEngineProviderCredentialReferenceRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/provider_credential_references/${serializePathParameter(credentialReferenceId, { name: 'credentialReferenceId', style: 'simple', explode: false })}/rotate`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export class KnowledgeOkfProfileApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an OKF profile */
  async create(body: KnowledgeOkfProfileRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeOkfBundleFile> {
    return this.client.request<KnowledgeOkfBundleFile>(backendApiPath(`/knowledge/okf/profile`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Update an OKF profile */
  async update(profileId: number, body: KnowledgeOkfProfileRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeOkfBundleFile> {
    return this.client.request<KnowledgeOkfBundleFile>(backendApiPath(`/knowledge/okf/profile/${serializePathParameter(profileId, { name: 'profileId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeOkfLogEntriesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an OKF log entry */
  async create(body: OkfLogEntry, requestOptions?: ApiRequestOptions): Promise<OkfLogEntry> {
    return this.client.request<OkfLogEntry>(backendApiPath(`/knowledge/okf/log_entries`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeOkfLogApi {
  public readonly entries: KnowledgeOkfLogEntriesApi;

  constructor(client: HttpClient) {
    this.entries = new KnowledgeOkfLogEntriesApi(client);
  }

}

export class KnowledgeOkfLintRunsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an OKF lint run */
  async create(body: OkfQualityRunRequest, requestOptions?: ApiRequestOptions): Promise<OkfQualityRun> {
    return this.client.request<OkfQualityRun>(backendApiPath(`/knowledge/okf/lint_runs`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeOkfEvalRunsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an OKF eval run */
  async create(body: OkfQualityRunRequest, requestOptions?: ApiRequestOptions): Promise<OkfQualityRun> {
    return this.client.request<OkfQualityRun>(backendApiPath(`/knowledge/okf/eval_runs`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeOkfConceptsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Publish an OKF concept */
  async publish(conceptId: number, body: OkfConceptPublishRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/okf/concepts/${serializePathParameter(conceptId, { name: 'conceptId', style: 'simple', explode: false })}/publish`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export class KnowledgeOkfCompileJobsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an OKF compile job */
  async create(body: OkfCompileJobRequest, requestOptions?: ApiRequestOptions): Promise<IngestionJob> {
    return this.client.request<IngestionJob>(backendApiPath(`/knowledge/okf/compile_jobs`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface KnowledgeOkfCandidatesListParams {
  spaceId: number;
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeOkfCandidatesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List OKF candidates */
  async list(params: KnowledgeOkfCandidatesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: OkfCandidateResult[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'space_id', value: params.spaceId, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: OkfCandidateResult[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/okf/candidates`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Approve an OKF candidate */
  async approve(candidateId: number, body: OkfCandidateReviewRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/okf/candidates/${serializePathParameter(candidateId, { name: 'candidateId', style: 'simple', explode: false })}/approve`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }

/** Reject an OKF candidate */
  async reject(candidateId: number, body: OkfCandidateReviewRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/okf/candidates/${serializePathParameter(candidateId, { name: 'candidateId', style: 'simple', explode: false })}/reject`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export class KnowledgeOkfBundleIndexApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Rebuild the OKF bundle index */
  async rebuild(body: OkfBundleIndexRebuildRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/okf/index/rebuild`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export class KnowledgeOkfBundleImportApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Import an OKF bundle from drive staging */
  async create(body: OkfBundleImportRequest, requestOptions?: ApiRequestOptions): Promise<OkfBundleImportResult> {
    return this.client.request<OkfBundleImportResult>(backendApiPath(`/knowledge/okf/imports`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeOkfBundleExportApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an OKF bundle export */
  async create(body: OkfBundleExportRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeOkfBundleFile> {
    return this.client.request<KnowledgeOkfBundleFile>(backendApiPath(`/knowledge/okf/exports`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve an OKF bundle export */
  async retrieve(exportId: number, requestOptions?: ApiRequestOptions): Promise<KnowledgeOkfBundleFile> {
    return this.client.request<KnowledgeOkfBundleFile>(backendApiPath(`/knowledge/okf/exports/${serializePathParameter(exportId, { name: 'exportId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export interface KnowledgeOkfBundleFilesListParams {
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeOkfBundleFilesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List OKF bundle files */
  async list(params?: KnowledgeOkfBundleFilesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeOkfBundleFile[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeOkfBundleFile[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/okf/bundle/files`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export class KnowledgeOkfBundleApi {
  public readonly files: KnowledgeOkfBundleFilesApi;
  public readonly export: KnowledgeOkfBundleExportApi;
  public readonly import: KnowledgeOkfBundleImportApi;
  public readonly index: KnowledgeOkfBundleIndexApi;

  constructor(client: HttpClient) {
    this.files = new KnowledgeOkfBundleFilesApi(client);
    this.export = new KnowledgeOkfBundleExportApi(client);
    this.import = new KnowledgeOkfBundleImportApi(client);
    this.index = new KnowledgeOkfBundleIndexApi(client);
  }

}

export class KnowledgeOkfApi {
  public readonly bundle: KnowledgeOkfBundleApi;
  public readonly candidates: KnowledgeOkfCandidatesApi;
  public readonly compileJobs: KnowledgeOkfCompileJobsApi;
  public readonly concepts: KnowledgeOkfConceptsApi;
  public readonly evalRuns: KnowledgeOkfEvalRunsApi;
  public readonly lintRuns: KnowledgeOkfLintRunsApi;
  public readonly log: KnowledgeOkfLogApi;
  public readonly profile: KnowledgeOkfProfileApi;

  constructor(client: HttpClient) {
    this.bundle = new KnowledgeOkfBundleApi(client);
    this.candidates = new KnowledgeOkfCandidatesApi(client);
    this.compileJobs = new KnowledgeOkfCompileJobsApi(client);
    this.concepts = new KnowledgeOkfConceptsApi(client);
    this.evalRuns = new KnowledgeOkfEvalRunsApi(client);
    this.lintRuns = new KnowledgeOkfLintRunsApi(client);
    this.log = new KnowledgeOkfLogApi(client);
    this.profile = new KnowledgeOkfProfileApi(client);
  }

}

export interface KnowledgeIndexesListParams {
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeIndexesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create a knowledge index */
  async create(body: KnowledgeIndexRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeIndex> {
    return this.client.request<KnowledgeIndex>(backendApiPath(`/knowledge/indexes`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** List knowledge indexes */
  async list(params?: KnowledgeIndexesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeIndex[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeIndex[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/indexes`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Retrieve a knowledge index */
  async retrieve(indexId: string, requestOptions?: ApiRequestOptions): Promise<KnowledgeIndex> {
    return this.client.request<KnowledgeIndex>(backendApiPath(`/knowledge/indexes/${serializePathParameter(indexId, { name: 'indexId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Rebuild a knowledge index */
  async rebuild(indexId: string, body: OkfBundleIndexRebuildRequest, requestOptions?: ApiRequestOptions): Promise<SdkWorkCommandData> {
    return this.client.request<SdkWorkCommandData>(backendApiPath(`/knowledge/indexes/${serializePathParameter(indexId, { name: 'indexId', style: 'simple', explode: false })}/rebuild`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export class KnowledgeGroupLaunchApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve the group knowledgebase launch capability state for the runtime deployment */
  async list(requestOptions?: ApiRequestOptions): Promise<GroupKnowledgebaseLaunchCapability> {
    return this.client.request<GroupKnowledgebaseLaunchCapability>(backendApiPath(`/knowledge/group_launch_capability`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeGroupApi {
  public readonly launch: KnowledgeGroupLaunchApi;

  constructor(client: HttpClient) {
    this.launch = new KnowledgeGroupLaunchApi(client);
  }

}

export class KnowledgeComplianceAuditLegalHoldsReleaseApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Release an audit legal hold */
  async create(holdId: string, body: KnowledgeAuditLegalHoldReleaseCommand, requestOptions?: ApiRequestOptions): Promise<KnowledgeAuditLegalHoldItem> {
    return this.client.request<KnowledgeAuditLegalHoldItem>(backendApiPath(`/knowledge/compliance/audit_legal_holds/${serializePathParameter(holdId, { name: 'holdId', style: 'simple', explode: false })}/release`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface KnowledgeComplianceAuditLegalHoldsListParams {
  cursor?: string;
  pageSize?: number;
}

export class KnowledgeComplianceAuditLegalHoldsApi {
  private client: HttpClient;
  public readonly release: KnowledgeComplianceAuditLegalHoldsReleaseApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.release = new KnowledgeComplianceAuditLegalHoldsReleaseApi(client);
  }


/** List active audit legal holds */
  async list(params?: KnowledgeComplianceAuditLegalHoldsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: KnowledgeAuditLegalHoldItem[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: KnowledgeAuditLegalHoldItem[]; pageInfo: PageInfo; }>(appendQueryString(backendApiPath(`/knowledge/compliance/audit_legal_holds`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create an audit legal hold */
  async create(body: CreateKnowledgeAuditLegalHoldRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeAuditLegalHoldItem> {
    return this.client.request<KnowledgeAuditLegalHoldItem>(backendApiPath(`/knowledge/compliance/audit_legal_holds`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeComplianceAuditEventsExportApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Export knowledge audit events for a subject */
  async create(body: ExportKnowledgeAuditEventsRequest, requestOptions?: ApiRequestOptions): Promise<KnowledgeAuditEventExport> {
    return this.client.request<KnowledgeAuditEventExport>(backendApiPath(`/knowledge/compliance/audit_events/export`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeComplianceAuditEventsAnonymizeActorApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Anonymize audit events for a subject */
  async create(body: AnonymizeKnowledgeAuditSubjectRequest, requestOptions?: ApiRequestOptions): Promise<AnonymizeKnowledgeAuditSubjectResult> {
    return this.client.request<AnonymizeKnowledgeAuditSubjectResult>(backendApiPath(`/knowledge/compliance/audit_events/anonymize_actor`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class KnowledgeComplianceAuditEventsApi {
  public readonly anonymizeActor: KnowledgeComplianceAuditEventsAnonymizeActorApi;
  public readonly export: KnowledgeComplianceAuditEventsExportApi;

  constructor(client: HttpClient) {
    this.anonymizeActor = new KnowledgeComplianceAuditEventsAnonymizeActorApi(client);
    this.export = new KnowledgeComplianceAuditEventsExportApi(client);
  }

}

export class KnowledgeComplianceApi {
  public readonly auditEvents: KnowledgeComplianceAuditEventsApi;
  public readonly auditLegalHolds: KnowledgeComplianceAuditLegalHoldsApi;

  constructor(client: HttpClient) {
    this.auditEvents = new KnowledgeComplianceAuditEventsApi(client);
    this.auditLegalHolds = new KnowledgeComplianceAuditLegalHoldsApi(client);
  }

}

export class KnowledgeApi {
  public readonly compliance: KnowledgeComplianceApi;
  public readonly group: KnowledgeGroupApi;
  public readonly indexes: KnowledgeIndexesApi;
  public readonly okf: KnowledgeOkfApi;
  public readonly providerCredentialReferences: KnowledgeProviderCredentialReferencesApi;
  public readonly providerHealth: KnowledgeProviderHealthApi;
  public readonly retrievalProfiles: KnowledgeRetrievalProfilesApi;
  public readonly retrievalTraces: KnowledgeRetrievalTracesApi;
  public readonly sources: KnowledgeSourcesApi;
  public readonly spaces: KnowledgeSpacesApi;
  public readonly tenants: KnowledgeTenantsApi;
  public readonly providerDefault: KnowledgeProviderDefaultApi;
  public readonly providerCatalog: KnowledgeProviderCatalogApi;
  public readonly documents: KnowledgeDocumentsApi;

  constructor(client: HttpClient) {
    this.compliance = new KnowledgeComplianceApi(client);
    this.group = new KnowledgeGroupApi(client);
    this.indexes = new KnowledgeIndexesApi(client);
    this.okf = new KnowledgeOkfApi(client);
    this.providerCredentialReferences = new KnowledgeProviderCredentialReferencesApi(client);
    this.providerHealth = new KnowledgeProviderHealthApi(client);
    this.retrievalProfiles = new KnowledgeRetrievalProfilesApi(client);
    this.retrievalTraces = new KnowledgeRetrievalTracesApi(client);
    this.sources = new KnowledgeSourcesApi(client);
    this.spaces = new KnowledgeSpacesApi(client);
    this.tenants = new KnowledgeTenantsApi(client);
    this.providerDefault = new KnowledgeProviderDefaultApi(client);
    this.providerCatalog = new KnowledgeProviderCatalogApi(client);
    this.documents = new KnowledgeDocumentsApi(client);
  }

}

export function createKnowledgeApi(client: HttpClient): KnowledgeApi {
  return new KnowledgeApi(client);
}

function appendQueryString(path: string, rawQueryString: string): string {
  const query = rawQueryString.replace(/^\?+/, '');
  if (!query) {
    return path;
  }
  return path.includes('?') ? `${path}&${query}` : `${path}?${query}`;
}

interface PathParameterSpec {
  name: string;
  style: string;
  explode: boolean;
}

function serializePathParameter(value: unknown, spec: PathParameterSpec): string {
  if (value === undefined || value === null) {
    return '';
  }

  const style = spec.style || 'simple';
  if (Array.isArray(value)) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (typeof value === 'object') {
    return serializePathObject(spec.name, value as Record<string, unknown>, style, spec.explode);
  }
  return pathPrefix(spec.name, style, false) + encodePathValue(serializePathPrimitive(value));
}

function serializePathArray(name: string, values: unknown[], style: string, explode: boolean): string {
  const serialized = values
    .filter((item) => item !== undefined && item !== null)
    .map((item) => encodePathValue(serializePathPrimitive(item)));
  if (serialized.length === 0) {
    return pathPrefix(name, style, false);
  }
  if (style === 'matrix') {
    return explode
      ? serialized.map((item) => `;${name}=${item}`).join('')
      : `;${name}=${serialized.join(',')}`;
  }
  return pathPrefix(name, style, false) + serialized.join(explode ? '.' : ',');
}

function serializePathObject(name: string, value: Record<string, unknown>, style: string, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return pathPrefix(name, style, true);
  }
  if (style === 'matrix') {
    return explode
      ? entries.map(([key, entryValue]) => `;${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join('')
      : `;${name}=${entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',')}`;
  }
  const serialized = explode
    ? entries.map(([key, entryValue]) => `${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join(style === 'label' ? '.' : ',')
    : entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',');
  return pathPrefix(name, style, true) + serialized;
}

function pathPrefix(name: string, style: string, _objectValue: boolean): string {
  if (style === 'label') return '.';
  if (style === 'matrix') return `;${name}`;
  return '';
}

function encodePathValue(value: string): string {
  return encodeURIComponent(value);
}

function serializePathPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}
interface QueryParameterSpec {
  name: string;
  value: unknown;
  style: string;
  explode: boolean;
  allowReserved: boolean;
  contentType?: string;
}

function buildQueryString(parameters: QueryParameterSpec[]): string {
  const pairs: string[] = [];
  for (const parameter of parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

function appendSerializedParameter(pairs: string[], parameter: QueryParameterSpec): void {
  if (parameter.value === undefined || parameter.value === null) {
    return;
  }

  if (parameter.contentType) {
    pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(JSON.stringify(parameter.value), parameter.allowReserved)}`);
    return;
  }

  const style = parameter.style || 'form';
  if (style === 'deepObject') {
    appendDeepObjectParameter(pairs, parameter.name, parameter.value, parameter.allowReserved);
    return;
  }

  if (Array.isArray(parameter.value)) {
    appendArrayParameter(pairs, parameter.name, parameter.value, style, parameter.explode, parameter.allowReserved);
    return;
  }

  if (typeof parameter.value === 'object') {
    appendObjectParameter(pairs, parameter.name, parameter.value as Record<string, unknown>, style, parameter.explode, parameter.allowReserved);
    return;
  }

  pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(serializePrimitive(parameter.value), parameter.allowReserved)}`);
}

function appendArrayParameter(
  pairs: string[],
  name: string,
  value: unknown[],
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const values = value
    .filter((item) => item !== undefined && item !== null)
    .map((item) => serializePrimitive(item));
  if (values.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const item of values) {
      pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(item, allowReserved)}`);
    }
    return;
  }

  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(values.join(','), allowReserved)}`);
}

function appendObjectParameter(
  pairs: string[],
  name: string,
  value: Record<string, unknown>,
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const [key, entryValue] of entries) {
      pairs.push(`${encodeQueryComponent(key)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
    }
    return;
  }

  const serialized = entries.flatMap(([key, entryValue]) => [key, serializePrimitive(entryValue)]).join(',');
  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serialized, allowReserved)}`);
}

function appendDeepObjectParameter(
  pairs: string[],
  name: string,
  value: unknown,
  allowReserved: boolean,
): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serializePrimitive(value), allowReserved)}`);
    return;
  }

  for (const [key, entryValue] of Object.entries(value as Record<string, unknown>)) {
    if (entryValue === undefined || entryValue === null) {
      continue;
    }
    pairs.push(`${encodeQueryComponent(`${name}[${key}]`)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
  }
}

function serializePrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function encodeQueryComponent(value: string): string {
  return encodeURIComponent(value);
}

function encodeQueryValue(value: string, allowReserved: boolean): string {
  const encoded = encodeURIComponent(value);
  if (!allowReserved) {
    return encoded;
  }
  return encoded.replace(/%3A/gi, ':')
    .replace(/%2F/gi, '/')
    .replace(/%3F/gi, '?')
    .replace(/%23/gi, '#')
    .replace(/%5B/gi, '[')
    .replace(/%5D/gi, ']')
    .replace(/%40/gi, '@')
    .replace(/%21/gi, '!')
    .replace(/%24/gi, '$')
    .replace(/%26/gi, '&')
    .replace(/%27/gi, "'")
    .replace(/%28/gi, '(')
    .replace(/%29/gi, ')')
    .replace(/%2A/gi, '*')
    .replace(/%2B/gi, '+')
    .replace(/%2C/gi, ',')
    .replace(/%3B/gi, ';')
    .replace(/%3D/gi, '=');
}
