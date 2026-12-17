export interface UpdateKnowledgeEngineProviderDefaultRequest {
  implementationId: string;
  credentialReferenceId?: string | null;
  clearCredentialReference: boolean;
  expectedVersion: string;
}
