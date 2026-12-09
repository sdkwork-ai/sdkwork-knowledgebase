import 'dart:convert';
import '../http/client.dart';
import '../models.dart';

import 'paths.dart';
import 'response_helpers.dart';


class KnowledgeApi {
  final HttpClient _client;

  KnowledgeApi(this._client);

  /// Consume a group knowledgebase launch ticket
  Future<GroupLaunchesConsumeResponse?> groupLaunchesConsume(ConsumeGroupKnowledgebaseLaunchTicketRequest body, String idempotencyKey) async {
    final requestHeaders = buildRequestHeaders(
      <String, HeaderParameterSpec>{
        'Idempotency-Key': HeaderParameterSpec(idempotencyKey, 'simple', false, null),
      },
      <String, HeaderParameterSpec>{},
    );
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/group_launches/consume'), body: payload, headers: requestHeaders, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : GroupLaunchesConsumeResponse.fromJson(map);
    })();
  }

  /// Create a knowledge space
  Future<SpacesCreateResponse201?> spacesCreate(CreateKnowledgeSpaceRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve a knowledge space
  Future<SpacesRetrieveResponse?> spacesRetrieve(String spaceId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesRetrieveResponse.fromJson(map);
    })();
  }

  /// Update a knowledge space
  Future<SpacesUpdateResponse?> spacesUpdate(String spaceId, UpdateKnowledgeSpaceRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesUpdateResponse.fromJson(map);
    })();
  }

  /// Delete a knowledge space
  Future<void> spacesDelete(String spaceId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}'));
  }

  /// Import a drive object into knowledgebase
  Future<DriveImportsCreateResponse201?> driveImportsCreate(KnowledgeDriveImportRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/drive_imports'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DriveImportsCreateResponse201.fromJson(map);
    })();
  }

  /// Import a Git repository into knowledgebase
  Future<GitImportsCreateResponse201?> gitImportsCreate(KnowledgeGitImportRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/git_imports'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : GitImportsCreateResponse201.fromJson(map);
    })();
  }

  /// Create an ingestion job
  Future<IngestsCreateResponse201?> ingestsCreate(KnowledgeIngestRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/ingests'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : IngestsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an ingestion job
  Future<IngestsRetrieveResponse?> ingestsRetrieve(String ingestId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/ingests/${serializePathParameter(ingestId, const PathParameterSpec('ingestId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : IngestsRetrieveResponse.fromJson(map);
    })();
  }

  /// List knowledge documents
  Future<DocumentsListResponse?> documentsList(String spaceId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('space_id', spaceId, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/documents'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsListResponse.fromJson(map);
    })();
  }

  /// Create a knowledge document
  Future<DocumentsCreateResponse201?> documentsCreate(CreateKnowledgeDocumentRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/documents'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve a knowledge document
  Future<DocumentsRetrieveResponse?> documentsRetrieve(String documentId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/documents/${serializePathParameter(documentId, const PathParameterSpec('documentId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsRetrieveResponse.fromJson(map);
    })();
  }

  /// Update a knowledge document
  Future<DocumentsUpdateResponse?> documentsUpdate(String documentId, CreateKnowledgeDocumentRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.appPath('/knowledge/documents/${serializePathParameter(documentId, const PathParameterSpec('documentId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsUpdateResponse.fromJson(map);
    })();
  }

  /// Delete a knowledge document
  Future<void> documentsDelete(String documentId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/documents/${serializePathParameter(documentId, const PathParameterSpec('documentId', 'simple', false))}'));
  }

  /// Retrieve authoritative knowledge document content
  Future<DocumentsContentListResponse?> documentsContentList(String documentId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/documents/${serializePathParameter(documentId, const PathParameterSpec('documentId', 'simple', false))}/content'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsContentListResponse.fromJson(map);
    })();
  }

  /// List document versions
  Future<DocumentsVersionsListResponse?> documentsVersionsList(String documentId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/documents/${serializePathParameter(documentId, const PathParameterSpec('documentId', 'simple', false))}/versions'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsVersionsListResponse.fromJson(map);
    })();
  }

  /// Create a document version
  Future<DocumentsVersionsCreateResponse201?> documentsVersionsCreate(String documentId, CreateKnowledgeDocumentVersionRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/documents/${serializePathParameter(documentId, const PathParameterSpec('documentId', 'simple', false))}/versions'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DocumentsVersionsCreateResponse201.fromJson(map);
    })();
  }

  /// List OKF concepts
  Future<OkfConceptsListResponse?> okfConceptsList(String spaceId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('space_id', spaceId, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/okf/concepts'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfConceptsListResponse.fromJson(map);
    })();
  }

  /// Retrieve an OKF concept
  Future<OkfConceptsRetrieveResponse?> okfConceptsRetrieve(String conceptId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/okf/concepts/${serializePathParameter(conceptId, const PathParameterSpec('conceptId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfConceptsRetrieveResponse.fromJson(map);
    })();
  }

  /// Delete an OKF concept
  Future<void> okfConceptsDelete(String conceptId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/okf/concepts/${serializePathParameter(conceptId, const PathParameterSpec('conceptId', 'simple', false))}'));
  }

  /// List OKF concept revisions
  Future<OkfConceptsRevisionsListResponse?> okfConceptsRevisionsList(String conceptId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/okf/concepts/${serializePathParameter(conceptId, const PathParameterSpec('conceptId', 'simple', false))}/revisions'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfConceptsRevisionsListResponse.fromJson(map);
    })();
  }

  /// Retrieve the OKF bundle index
  Future<OkfBundleIndexRetrieveResponse?> okfBundleIndexRetrieve(String spaceId) async {
    final query = buildQueryString([
      QueryParameterSpec('space_id', spaceId, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/okf/index'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfBundleIndexRetrieveResponse.fromJson(map);
    })();
  }

  /// Retrieve the OKF bundle log
  Future<OkfBundleLogRetrieveResponse?> okfBundleLogRetrieve(String spaceId) async {
    final query = buildQueryString([
      QueryParameterSpec('space_id', spaceId, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/okf/log'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfBundleLogRetrieveResponse.fromJson(map);
    })();
  }

  /// Retrieve the OKF bundle profile
  Future<OkfBundleProfileRetrieveResponse?> okfBundleProfileRetrieve(String spaceId) async {
    final query = buildQueryString([
      QueryParameterSpec('space_id', spaceId, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/okf/profile'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfBundleProfileRetrieveResponse.fromJson(map);
    })();
  }

  /// Create an OKF query
  Future<OkfQueriesCreateResponse201?> okfQueriesCreate(OkfQueryRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/okf/queries'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfQueriesCreateResponse201.fromJson(map);
    })();
  }

  /// File an answer for an OKF query
  Future<OkfQueriesFileAnswerResponse?> okfQueriesFileAnswer(String queryId, OkfFileAnswerRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/okf/queries/${serializePathParameter(queryId, const PathParameterSpec('queryId', 'simple', false))}/file_answer'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfQueriesFileAnswerResponse.fromJson(map);
    })();
  }

  /// Create an OKF context pack
  Future<OkfContextPacksCreateResponse201?> okfContextPacksCreate(OkfContextPackRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/okf/context_packs'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfContextPacksCreateResponse201.fromJson(map);
    })();
  }

  /// List knowledge browser view
  Future<SpacesBrowserListResponse?> spacesBrowserList(String spaceId, String view, [String? parentId, String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('view', view, 'form', true, false, null),
      QueryParameterSpec('parent_id', parentId, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/browser'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesBrowserListResponse.fromJson(map);
    })();
  }

  /// Create a knowledge retrieval
  Future<RetrievalsCreateResponse201?> retrievalsCreate(KnowledgeRetrievalRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/retrievals'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : RetrievalsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve a knowledge retrieval result
  Future<RetrievalsRetrieveResponse?> retrievalsRetrieve(String retrievalId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/retrievals/${serializePathParameter(retrievalId, const PathParameterSpec('retrievalId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : RetrievalsRetrieveResponse.fromJson(map);
    })();
  }

  /// Create a knowledge context pack
  Future<ContextPacksCreateResponse201?> contextPacksCreate(KnowledgeContextPackRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/context_packs'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : ContextPacksCreateResponse201.fromJson(map);
    })();
  }

  /// Create a knowledge agent profile
  Future<AgentProfilesCreateResponse201?> agentProfilesCreate(KnowledgeAgentProfileRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/agent_profiles'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve a knowledge agent profile
  Future<AgentProfilesRetrieveResponse?> agentProfilesRetrieve(String profileId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesRetrieveResponse.fromJson(map);
    })();
  }

  /// Update a knowledge agent profile
  Future<AgentProfilesUpdateResponse?> agentProfilesUpdate(String profileId, KnowledgeAgentProfileRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesUpdateResponse.fromJson(map);
    })();
  }

  /// Delete a knowledge agent profile
  Future<void> agentProfilesDelete(String profileId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}'));
  }

  /// List agent profile bindings
  Future<AgentProfilesBindingsListResponse?> agentProfilesBindingsList(String profileId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}/bindings'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesBindingsListResponse.fromJson(map);
    })();
  }

  /// Create an agent profile binding
  Future<AgentProfilesBindingsCreateResponse201?> agentProfilesBindingsCreate(String profileId, KnowledgeAgentBindingRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}/bindings'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesBindingsCreateResponse201.fromJson(map);
    })();
  }

  /// Update an agent profile binding
  Future<AgentProfilesBindingsUpdateResponse?> agentProfilesBindingsUpdate(String profileId, String bindingId, KnowledgeAgentBindingRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}/bindings/${serializePathParameter(bindingId, const PathParameterSpec('bindingId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesBindingsUpdateResponse.fromJson(map);
    })();
  }

  /// Delete an agent profile binding
  Future<void> agentProfilesBindingsDelete(String profileId, String bindingId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}/bindings/${serializePathParameter(bindingId, const PathParameterSpec('bindingId', 'simple', false))}'));
  }

  /// Preview retrieval for an agent profile
  Future<AgentProfilesRetrievalPreviewCreateResponse201?> agentProfilesRetrievalPreviewCreate(String profileId, KnowledgeRetrievalRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}/retrieval_preview'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesRetrievalPreviewCreateResponse201.fromJson(map);
    })();
  }

  /// Chat with a knowledge-backed agent profile
  Future<AgentProfilesChatCreateResponse201?> agentProfilesChatCreate(String profileId, KnowledgeAgentChatRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/agent_profiles/${serializePathParameter(profileId, const PathParameterSpec('profileId', 'simple', false))}/chat'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : AgentProfilesChatCreateResponse201.fromJson(map);
    })();
  }

  /// List knowledge space context bindings
  Future<SpacesContextBindingsListResponse?> spacesContextBindingsList(String spaceId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/context_bindings'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesContextBindingsListResponse.fromJson(map);
    })();
  }

  /// Create a knowledge space context binding
  Future<SpacesContextBindingsCreateResponse201?> spacesContextBindingsCreate(String spaceId, CreateKnowledgeSpaceContextBindingRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/context_bindings'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesContextBindingsCreateResponse201.fromJson(map);
    })();
  }

  /// List knowledge space members
  Future<SpacesMembersListResponse?> spacesMembersList(String spaceId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/members'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesMembersListResponse.fromJson(map);
    })();
  }

  /// Grant knowledge space member access
  Future<SpacesMembersCreateResponse201?> spacesMembersCreate(String spaceId, GrantKnowledgeSpaceMemberRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/members'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : SpacesMembersCreateResponse201.fromJson(map);
    })();
  }

  /// Revoke knowledge space member access
  Future<void> spacesMembersDelete(String spaceId, String subjectType, String subjectId) async {
    final query = buildQueryString([
      QueryParameterSpec('subject_type', subjectType, 'form', true, false, null),
      QueryParameterSpec('subject_id', subjectId, 'form', true, false, null)
    ]);
    await _client.delete(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/members'), query));
  }

  /// Retrieve a knowledge space context binding
  Future<ContextBindingsRetrieveResponse?> contextBindingsRetrieve(String bindingId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/context_bindings/${serializePathParameter(bindingId, const PathParameterSpec('bindingId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : ContextBindingsRetrieveResponse.fromJson(map);
    })();
  }

  /// Update a knowledge space context binding
  Future<ContextBindingsUpdateResponse?> contextBindingsUpdate(String bindingId, UpdateKnowledgeSpaceContextBindingRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.appPath('/knowledge/context_bindings/${serializePathParameter(bindingId, const PathParameterSpec('bindingId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : ContextBindingsUpdateResponse.fromJson(map);
    })();
  }

  /// Delete a knowledge space context binding
  Future<void> contextBindingsDelete(String bindingId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/context_bindings/${serializePathParameter(bindingId, const PathParameterSpec('bindingId', 'simple', false))}'));
  }

  /// Upsert an OKF concept revision
  Future<OkfConceptsUpdateResponse?> okfConceptsUpdate(OkfConceptUpsertRequest body) async {
    final payload = body.toJson();
    final response = await _client.put(ApiPaths.appPath('/knowledge/okf/concepts/upsert'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfConceptsUpdateResponse.fromJson(map);
    })();
  }

  /// Create an OKF bundle export
  Future<OkfBundleExportCreateResponse201?> okfBundleExportCreate(OkfBundleExportRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/okf/exports'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfBundleExportCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an OKF bundle export
  Future<OkfBundleExportRetrieveResponse?> okfBundleExportRetrieve(String exportId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/okf/exports/${serializePathParameter(exportId, const PathParameterSpec('exportId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfBundleExportRetrieveResponse.fromJson(map);
    })();
  }

  /// Import an OKF bundle from drive staging
  Future<OkfBundleImportCreateResponse201?> okfBundleImportCreate(OkfBundleImportRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/okf/imports'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfBundleImportCreateResponse201.fromJson(map);
    })();
  }

  /// Create an OKF bundle lint run
  Future<OkfLintRunsCreateResponse201?> okfLintRunsCreate(OkfQualityRunRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/okf/lint_runs'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : OkfLintRunsCreateResponse201.fromJson(map);
    })();
  }

  /// List WeChat official accounts
  Future<WechatOfficialAccountsListResponse?> wechatOfficialAccountsList([String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/wechat/official_accounts'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatOfficialAccountsListResponse.fromJson(map);
    })();
  }

  /// Replace WeChat official accounts
  Future<WechatOfficialAccountsUpdateResponse?> wechatOfficialAccountsUpdate(KnowledgeWechatReplaceOfficialAccountsRequest body) async {
    final payload = body.toJson();
    final response = await _client.put(ApiPaths.appPath('/knowledge/wechat/official_accounts'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatOfficialAccountsUpdateResponse.fromJson(map);
    })();
  }

  /// List WeChat official account fan tags
  Future<WechatOfficialAccountsFanTagsListResponse?> wechatOfficialAccountsFanTagsList(String accountId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/wechat/official_accounts/${serializePathParameter(accountId, const PathParameterSpec('accountId', 'simple', false))}/fan_tags'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatOfficialAccountsFanTagsListResponse.fromJson(map);
    })();
  }

  /// List WeChat applets
  Future<WechatAppletsListResponse?> wechatAppletsList([String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/wechat/applets'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatAppletsListResponse.fromJson(map);
    })();
  }

  /// Replace WeChat applets
  Future<WechatAppletsUpdateResponse?> wechatAppletsUpdate(KnowledgeWechatReplaceAppletsRequest body) async {
    final payload = body.toJson();
    final response = await _client.put(ApiPaths.appPath('/knowledge/wechat/applets'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatAppletsUpdateResponse.fromJson(map);
    })();
  }

  /// Publish WeChat articles
  Future<WechatArticlesPublishResponse?> wechatArticlesPublish(KnowledgeWechatArticlesPublishRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/wechat/articles/publish'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatArticlesPublishResponse.fromJson(map);
    })();
  }

  /// Preview WeChat articles
  Future<WechatArticlesPreviewResponse?> wechatArticlesPreview(KnowledgeWechatArticlesPreviewRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/wechat/articles/preview'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WechatArticlesPreviewResponse.fromJson(map);
    })();
  }

  /// Sync knowledge space documents to a Git repository
  Future<GitSyncsCreateResponse201?> gitSyncsCreate(KnowledgeGitSyncRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/git_syncs'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : GitSyncsCreateResponse201.fromJson(map);
    })();
  }

  /// List knowledge market catalog listings
  Future<MarketListingsListResponse?> marketListingsList([String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/market/listings'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : MarketListingsListResponse.fromJson(map);
    })();
  }

  /// Subscribe to a knowledge market listing
  Future<MarketSubscriptionsCreateResponse201?> marketSubscriptionsCreate(KnowledgeMarketSubscriptionRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/market/subscriptions'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : MarketSubscriptionsCreateResponse201.fromJson(map);
    })();
  }

  /// Unsubscribe from a knowledge market listing
  Future<void> marketSubscriptionsDelete(String listingId) async {
    await _client.delete(ApiPaths.appPath('/knowledge/market/subscriptions/${serializePathParameter(listingId, const PathParameterSpec('listingId', 'simple', false))}'));
  }

  /// Create a knowledge media task (image generation or speech-to-text)
  Future<MediaTasksCreateResponse201?> mediaTasksCreate(KnowledgeMediaTaskRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/media_tasks'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : MediaTasksCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve Wiki publication
  Future<WikiPublicationsRetrieveResponse?> wikiPublicationsRetrieve(String spaceId) async {
    final response = await _client.get(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_publication'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiPublicationsRetrieveResponse.fromJson(map);
    })();
  }

  /// Activate Wiki publication
  Future<WikiPublicationsActivateResponse?> wikiPublicationsActivate(String spaceId, KnowledgeWikiPublicationVersionCommandRequest body, String idempotencyKey) async {
    final requestHeaders = buildRequestHeaders(
      <String, HeaderParameterSpec>{
        'Idempotency-Key': HeaderParameterSpec(idempotencyKey, 'simple', false, null),
      },
      <String, HeaderParameterSpec>{},
    );
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_publication/activate'), body: payload, headers: requestHeaders, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiPublicationsActivateResponse.fromJson(map);
    })();
  }

  /// Pause Wiki publication
  Future<WikiPublicationsPauseResponse?> wikiPublicationsPause(String spaceId, KnowledgeWikiPublicationVersionCommandRequest body, String idempotencyKey) async {
    final requestHeaders = buildRequestHeaders(
      <String, HeaderParameterSpec>{
        'Idempotency-Key': HeaderParameterSpec(idempotencyKey, 'simple', false, null),
      },
      <String, HeaderParameterSpec>{},
    );
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_publication/pause'), body: payload, headers: requestHeaders, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiPublicationsPauseResponse.fromJson(map);
    })();
  }

  /// Publish Wiki source file
  Future<WikiSourceFilesPublishResponse?> wikiSourceFilesPublish(String spaceId, String sourceFileUuid, PublishKnowledgeWikiSourceFileRequest body, String idempotencyKey) async {
    final requestHeaders = buildRequestHeaders(
      <String, HeaderParameterSpec>{
        'Idempotency-Key': HeaderParameterSpec(idempotencyKey, 'simple', false, null),
      },
      <String, HeaderParameterSpec>{},
    );
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_source_files/${serializePathParameter(sourceFileUuid, const PathParameterSpec('sourceFileUuid', 'simple', false))}/publish'), body: payload, headers: requestHeaders, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiSourceFilesPublishResponse.fromJson(map);
    })();
  }

  /// Unpublish Wiki source file
  Future<WikiSourceFilesUnpublishResponse?> wikiSourceFilesUnpublish(String spaceId, String sourceFileUuid, KnowledgeWikiSourceFileVersionCommandRequest body, String idempotencyKey) async {
    final requestHeaders = buildRequestHeaders(
      <String, HeaderParameterSpec>{
        'Idempotency-Key': HeaderParameterSpec(idempotencyKey, 'simple', false, null),
      },
      <String, HeaderParameterSpec>{},
    );
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_source_files/${serializePathParameter(sourceFileUuid, const PathParameterSpec('sourceFileUuid', 'simple', false))}/unpublish'), body: payload, headers: requestHeaders, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiSourceFilesUnpublishResponse.fromJson(map);
    })();
  }

  /// Change Wiki source file visibility
  Future<WikiSourceFilesVisibilityUpdateResponse?> wikiSourceFilesVisibilityUpdate(String spaceId, String sourceFileUuid, ChangeKnowledgeWikiSourceFileVisibilityRequest body, String idempotencyKey) async {
    final requestHeaders = buildRequestHeaders(
      <String, HeaderParameterSpec>{
        'Idempotency-Key': HeaderParameterSpec(idempotencyKey, 'simple', false, null),
      },
      <String, HeaderParameterSpec>{},
    );
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_source_files/${serializePathParameter(sourceFileUuid, const PathParameterSpec('sourceFileUuid', 'simple', false))}/visibility'), body: payload, headers: requestHeaders, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiSourceFilesVisibilityUpdateResponse.fromJson(map);
    })();
  }

  /// List Wiki source files
  Future<WikiSourceFilesListResponse?> wikiSourceFilesList(String spaceId, [String? cursor, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.appPath('/knowledge/spaces/${serializePathParameter(spaceId, const PathParameterSpec('spaceId', 'simple', false))}/wiki_source_files'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : WikiSourceFilesListResponse.fromJson(map);
    })();
  }
}

class PathParameterSpec {
  final String name;
  final String style;
  final bool explode;

  const PathParameterSpec(this.name, this.style, this.explode);
}

String serializePathParameter(dynamic value, PathParameterSpec spec) {
  if (value == null) return '';
  final style = spec.style.trim().isEmpty ? 'simple' : spec.style;
  if (value is Iterable) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (value is Map) {
    return serializePathObject(spec.name, value, style, spec.explode);
  }
  return pathPrimitivePrefix(spec.name, style) + Uri.encodeComponent(value.toString());
}

String serializePathArray(String name, Iterable values, String style, bool explode) {
  final serialized = values.where((item) => item != null).map((item) => Uri.encodeComponent(item.toString())).toList();
  if (serialized.isEmpty) return pathPrefix(name, style);
  if (style == 'matrix') {
    if (explode) {
      return serialized.map((item) => ';$name=$item').join();
    }
    return ';$name=${serialized.join(',')}';
  }
  final separator = explode ? '.' : ',';
  return pathPrefix(name, style) + serialized.join(separator);
}

String serializePathObject(String name, Map values, String style, bool explode) {
  final entries = <String>[];
  final exploded = <String>[];
  values.forEach((key, value) {
    if (value == null) return;
    final escapedKey = Uri.encodeComponent(key.toString());
    final escapedValue = Uri.encodeComponent(value.toString());
    if (explode) {
      if (style == 'matrix') {
        exploded.add(';$escapedKey=$escapedValue');
      } else {
        exploded.add('$escapedKey=$escapedValue');
      }
    } else {
      entries.add(escapedKey);
      entries.add(escapedValue);
    }
  });
  if (style == 'matrix') {
    if (explode) return exploded.join();
    return ';$name=${entries.join(',')}';
  }
  if (explode) {
    final separator = style == 'label' ? '.' : ',';
    return pathPrefix(name, style) + exploded.join(separator);
  }
  return pathPrefix(name, style) + entries.join(',');
}

String pathPrefix(String name, String style) {
  if (style == 'label') return '.';
  if (style == 'matrix') return ';$name';
  return '';
}

String pathPrimitivePrefix(String name, String style) {
  return style == 'matrix' ? ';$name=' : pathPrefix(name, style);
}
class QueryParameterSpec {
  final String name;
  final dynamic value;
  final String style;
  final bool explode;
  final bool allowReserved;
  final String? contentType;

  const QueryParameterSpec(
    this.name,
    this.value,
    this.style,
    this.explode,
    this.allowReserved,
    this.contentType,
  );
}

String buildQueryString(List<QueryParameterSpec> parameters) {
  final pairs = <String>[];
  for (final parameter in parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

void appendSerializedParameter(List<String> pairs, QueryParameterSpec parameter) {
  final value = parameter.value;
  if (value == null) return;

  final contentType = parameter.contentType;
  if (contentType != null && contentType.trim().isNotEmpty) {
    pairs.add('${urlEncode(parameter.name)}=${encodeQueryValue(jsonEncode(value), parameter.allowReserved)}');
    return;
  }

  final style = parameter.style.trim().isEmpty ? 'form' : parameter.style;
  if (style == 'deepObject' && value is Map) {
    appendDeepObjectParameter(pairs, parameter.name, value, parameter.allowReserved);
    return;
  }
  if (value is Iterable) {
    appendArrayParameter(pairs, parameter.name, value, style, parameter.explode, parameter.allowReserved);
    return;
  }
  if (value is Map) {
    appendObjectParameter(pairs, parameter.name, value, style, parameter.explode, parameter.allowReserved);
    return;
  }
  pairs.add('${urlEncode(parameter.name)}=${encodeQueryValue(value.toString(), parameter.allowReserved)}');
}

void appendArrayParameter(
  List<String> pairs,
  String name,
  Iterable values,
  String style,
  bool explode,
  bool allowReserved,
) {
  final serialized = values.where((item) => item != null).map((item) => item.toString()).toList();
  if (serialized.isEmpty) return;
  if (style == 'form' && explode) {
    for (final item in serialized) {
      pairs.add('${urlEncode(name)}=${encodeQueryValue(item, allowReserved)}');
    }
    return;
  }
  pairs.add('${urlEncode(name)}=${encodeQueryValue(serialized.join(','), allowReserved)}');
}

void appendObjectParameter(
  List<String> pairs,
  String name,
  Map values,
  String style,
  bool explode,
  bool allowReserved,
) {
  final serialized = <String>[];
  values.forEach((key, value) {
    if (value == null) return;
    if (style == 'form' && explode) {
      pairs.add('${urlEncode(key.toString())}=${encodeQueryValue(value.toString(), allowReserved)}');
      return;
    }
    serialized.add(key.toString());
    serialized.add(value.toString());
  });
  if (serialized.isNotEmpty) {
    pairs.add('${urlEncode(name)}=${encodeQueryValue(serialized.join(','), allowReserved)}');
  }
}

void appendDeepObjectParameter(List<String> pairs, String name, Map values, bool allowReserved) {
  values.forEach((key, value) {
    if (value != null) {
      pairs.add('${urlEncode('$name[$key]')}=${encodeQueryValue(value.toString(), allowReserved)}');
    }
  });
}

String encodeQueryValue(String value, bool allowReserved) {
  var encoded = urlEncode(value);
  if (!allowReserved) return encoded;
  const replacements = <String, String>{
    '%3A': ':',
    '%2F': '/',
    '%3F': '?',
    '%23': '#',
    '%5B': '[',
    '%5D': ']',
    '%40': '@',
    '%21': '!',
    '%24': r'$',
    '%26': '&',
    '%27': "'",
    '%28': '(',
    '%29': ')',
    '%2A': '*',
    '%2B': '+',
    '%2C': ',',
    '%3B': ';',
    '%3D': '=',
  };
  replacements.forEach((escaped, reserved) {
    encoded = encoded.replaceAll(escaped, reserved);
  });
  return encoded;
}

String urlEncode(String value) => Uri.encodeQueryComponent(value);
class HeaderParameterSpec {
  final dynamic value;
  final String style;
  final bool explode;
  final String? contentType;

  HeaderParameterSpec(this.value, this.style, this.explode, this.contentType);
}

Map<String, String>? buildRequestHeaders(
  Map<String, HeaderParameterSpec> headers, [
  Map<String, HeaderParameterSpec> cookies = const {},
]) {
  final requestHeaders = <String, String>{};

  headers.forEach((name, parameter) {
    final serialized = serializeParameterValue(parameter);
    if (serialized != null) {
      requestHeaders[name] = serialized;
    }
  });

  final cookieHeader = buildCookieHeader(cookies);
  if (cookieHeader != null && cookieHeader.isNotEmpty) {
    requestHeaders['Cookie'] = requestHeaders.containsKey('Cookie')
        ? '${requestHeaders['Cookie']}; $cookieHeader'
        : cookieHeader;
  }

  return requestHeaders.isEmpty ? null : requestHeaders;
}

String? buildCookieHeader(Map<String, HeaderParameterSpec> cookies) {
  final pairs = <String>[];
  cookies.forEach((name, parameter) {
    final serialized = serializeParameterValue(parameter);
    if (serialized != null) {
      pairs.add('${Uri.encodeComponent(name)}=${Uri.encodeComponent(serialized)}');
    }
  });
  return pairs.isEmpty ? null : pairs.join('; ');
}

String? serializeParameterValue(HeaderParameterSpec? parameter) {
  final value = parameter?.value;
  if (value == null) return null;
  if (parameter!.contentType != null && parameter.contentType!.trim().isNotEmpty) {
    return jsonEncode(value);
  }
  if (value is DateTime) return value.toIso8601String();
  if (value is Iterable) {
    return value
        .where((item) => item != null)
        .map((item) => item.toString())
        .whereType<String>()
        .join(',');
  }
  if (value is Map) {
    final serialized = <String>[];
    value.forEach((key, item) {
      if (item == null) return;
      if (parameter.explode) {
        serialized.add('$key=$item');
      } else {
        serialized.add(key.toString());
        serialized.add(item.toString());
      }
    });
    return serialized.join(',');
  }
  return value.toString();
}
