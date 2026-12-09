export interface KnowledgeWechatPublishOutcome {
  accountId: string;
  accepted: boolean;
  status: 'accepted' | 'duplicate' | 'failed';
  publishId?: string;
  error?: string;
}
