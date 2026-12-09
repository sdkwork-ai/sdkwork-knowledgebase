import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';

import { PublishModal } from '../PublishModal';

const documents = [
  {
    id: 'doc-1',
    title: 'Publishable document',
  },
] as never;

describe('PublishModal platform capability alignment', () => {
  it('advertises only channels the deployment can actually publish to', () => {
    const markup = renderToStaticMarkup(
      React.createElement(PublishModal, { documents, onClose: () => undefined }),
    );

    // WeChat is the only in-app publish channel.
    expect(markup).toContain('微信公众号');
    expect(markup).toContain('已接入');

    // Platform-tool channels are named as such, not as in-app integrations.
    for (const platform of ['Facebook', 'X / Twitter', '抖音']) {
      expect(markup).toContain(platform);
    }
    expect(markup).toContain('平台工具提供');

    // Channels without a public creator-publishing API are marked unavailable.
    expect(markup).toContain('头条号');
    expect(markup).toContain('小红书');
    expect(markup).toContain('暂不支持');

    // No fake CMS/blog integrations that no provider implements.
    for (const fake of ['WordPress', 'Ghost', 'Notion', 'Medium', 'Hashnode', 'Blogger', 'Shopify', 'Dev.to', '语雀', '知乎']) {
      expect(markup).not.toContain(fake);
    }
  });
});
