import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  configureKnowledgebaseAppSdk,
  KnowledgebaseErrorCodes,
  setKnowledgebaseApiEnabled,
} from 'sdkwork-knowledgebase-pc-core';

import { WechatService, type OfficialAccount, type WechatAppletConfig } from './wechat';

const officialAccount: OfficialAccount = {
  id: 'official-1',
  name: 'Official account',
  type: 'service',
  avatar: 'https://media.example.test/official.png',
  appId: 'wx-official-1',
  appSecret: 'secret',
};

const applet: WechatAppletConfig = {
  id: 'applet-1',
  name: 'Applet',
  appId: 'wx-applet-1',
  path: 'pages/index/index',
  avatar: 'https://media.example.test/applet.png',
};

const article = {
  id: 'article-1',
  title: 'Article',
  author: 'Author',
  content: 'Body',
};

const failClosedOperations: Array<[string, () => Promise<unknown>]> = [
  ['list official accounts', () => WechatService.getOfficialAccounts()],
  ['save official accounts', () => WechatService.saveOfficialAccounts([officialAccount])],
  ['list applets', () => WechatService.getApplets()],
  ['save applets', () => WechatService.saveApplets([applet])],
  ['list fan tags', () => WechatService.listFanTags('official-1')],
  ['publish articles', () => WechatService.publishArticles(['official-1'], [article])],
  ['send previews', () => WechatService.sendPreview('official-1', ['wechat-user'], [article])],
  ['auto-format content', () => WechatService.autoFormatContent('Body', 'clean')],
];

beforeEach(() => {
  setKnowledgebaseApiEnabled(false);
  vi.stubEnv('VITE_SDKWORK_KNOWLEDGEBASE_ENABLE_DEMO_MODE', 'true');
  vi.useFakeTimers();
});

afterEach(() => {
  setKnowledgebaseApiEnabled(false);
  vi.unstubAllEnvs();
  vi.useRealTimers();
});

describe('WechatService fail-closed behavior', () => {
  it.each(failClosedOperations)(
    'rejects %s when the composed app SDK is unavailable even in demo mode',
    async (_name, operation) => {
      const assertion = expect(operation()).rejects.toMatchObject({
        code: KnowledgebaseErrorCodes.API_UNAVAILABLE_WECHAT,
      });

      await vi.runAllTimersAsync();
      await assertion;
    },
  );
});

describe('WechatService publish idempotency and outcomes', () => {
  it('forwards the caller idempotency key and surfaces per-account outcomes', async () => {
    const publish = vi.fn(async () => ({
      accepted: true,
      status: 'partial',
      outcomes: [
        { accountId: 'official-1', accepted: true, status: 'accepted', publishId: 'PUBLISH_1' },
        { accountId: 'official-2', accepted: false, status: 'failed', error: 'upstream rejected' },
      ],
    }));
    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          wechat: {
            articles: { publish },
          },
        },
      } as never,
      setTokenManager() {
        // The service boundary is stubbed; the registry still requires a client.
      },
    });
    setKnowledgebaseApiEnabled(true);

    const result = await WechatService.publishArticles(
      ['official-1', 'official-2'],
      [article],
      { idempotencyKey: 'publish-attempt-1' },
    );

    expect(publish).toHaveBeenCalledWith(
      expect.objectContaining({ idempotencyKey: 'publish-attempt-1' }),
    );
    expect(result.status).toBe('partial');
    expect(result.outcomes).toEqual([
      { accountId: 'official-1', accepted: true, status: 'accepted', publishId: 'PUBLISH_1' },
      { accountId: 'official-2', accepted: false, status: 'failed', error: 'upstream rejected' },
    ]);
  });
});
