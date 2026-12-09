import type { KnowledgeWechatPublishOutcome } from './knowledge-wechat-publish-outcome';

export interface KnowledgeWechatOperationResult {
  accepted: true;
  status: 'accepted' | 'validated' | 'partial';
  outcomes?: KnowledgeWechatPublishOutcome[];
}
