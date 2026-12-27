/**
 * Composed app SDK contract types re-exported for capability packages.
 * Feature modules must import SDK DTO types from pc-core, not from generated SDK packages.
 */
export type {
  IngestionJob,
  AuthTokenManager,
  KnowledgeAccessLevel,
  KnowledgeAgentChatCitation,
  KnowledgeAgentKnowledgeMode,
  KnowledgeBrowserListData,
  KnowledgeBrowserNode,
  KnowledgeBrowserView,
  KnowledgeDocumentContent,
  KnowledgeEngineCapability,
  KnowledgeEngineDescriptor,
  KnowledgeEngineProviderBinding,
  KnowledgeEngineProviderBindingState,
  KnowledgeEngineProviderCatalog,
  CreateKnowledgeSpaceCategoryRequest,
  KnowledgeSpaceCategoryRecord,
  KnowledgeSpaceContextBinding,
  KnowledgeSpaceProviderSelection,
  KnowledgeSpaceMember,
  KnowledgeSpaceMemberRole,
  KnowledgeWechatApplet,
  KnowledgeWechatArticle,
  KnowledgeWechatOfficialAccount,
  KnowledgeWikiIndexState,
  KnowledgeWikiPagePublicationState,
  KnowledgeWikiPublication,
  KnowledgeWikiPublicationMode,
  KnowledgeWikiPublicationStatus,
  KnowledgeWikiSourceFile,
  KnowledgeWikiSourceFileCommandResult,
  KnowledgeWikiSourceFileKind,
  KnowledgeWikiSourceState,
  KnowledgeWikiUpdatePolicy,
  KnowledgeWikiVisibility,
  SdkworkKnowledgebaseAppClient,
  UpdateKnowledgeSpaceCategoryRequest,
  UpdateKnowledgeSpaceProviderRequest,
} from '@sdkwork/knowledgebase-app-sdk';

export type {
  DriveNode,
  DriveNodeProperty,
  DriveUploaderProfile,
  SdkworkDriveAppClient,
} from '@sdkwork/drive-app-sdk';

export type {
  AgentRecord,
  AgentSessionRecord,
  CreateAgentSessionRequest,
  CreateAgentTurnRequest,
  SdkworkAppClient as SdkworkAgentsAppClient,
  TurnRichToolEvent,
} from '@sdkwork/agents-app-sdk';
