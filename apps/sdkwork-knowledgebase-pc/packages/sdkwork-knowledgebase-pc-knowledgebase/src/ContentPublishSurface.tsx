import React, { Suspense } from 'react';
import type { DocumentMeta } from './services/document';

/**
 * The WeChat publish workspace the multi-channel publish dialog hands off to.
 *
 * It is rendered by the knowledge app itself instead of a host route. An
 * embedded knowledge workspace (a host that mounts the app under its own
 * router) declares no `/wechat-publish` destination, so navigating there is
 * accepted by the router and then dropped with no visible change; rendering the
 * workspace in place makes the handoff independent of the host's route table
 * and keeps the open documents of the editor intact.
 */
export interface ContentPublishSurfaceProps {
  /** Documents the publish workspace opens with. */
  documents: DocumentMeta[];
  /** Returns to the knowledge workspace without publishing. */
  onClose: () => void;
}

// The publish workspace is only reachable after the user picks it, so it stays
// a lazy module: the editor's first render never carries its weight.
const WechatPublishPage = React.lazy(async () => {
  const module = await import('./WechatPublishPage');
  return { default: module.WechatPublishPage };
});

/** Full-viewport publish workspace layered over the knowledge workspace. */
export function ContentPublishSurface({ documents, onClose }: ContentPublishSurfaceProps) {
  return (
    <div
      className="fixed inset-0 z-[120] flex min-h-0 min-w-0 overflow-hidden bg-[var(--color-kb-bg-app)]"
      data-knowledge-publish-surface="wechat"
    >
      <Suspense fallback={null}>
        <WechatPublishPage documents={documents} onClose={onClose} />
      </Suspense>
    </div>
  );
}
