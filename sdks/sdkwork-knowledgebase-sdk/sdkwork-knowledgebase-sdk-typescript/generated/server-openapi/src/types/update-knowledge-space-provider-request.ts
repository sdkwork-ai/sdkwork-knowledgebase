export interface UpdateKnowledgeSpaceProviderRequest {
  implementationId: string;
  bindingId?: string | null;
  expectedBindingVersion?: string | null;
}
