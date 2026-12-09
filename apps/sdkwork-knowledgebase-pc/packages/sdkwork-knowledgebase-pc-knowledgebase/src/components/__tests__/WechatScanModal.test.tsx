// @vitest-environment jsdom
import { render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mocks, runtimeConfig, t } = vi.hoisted(() => ({
  mocks: {
    isAvailable: vi.fn(() => true),
    kbId: vi.fn(() => 'kb-1' as string | null),
    create: vi.fn(),
    wait: vi.fn(),
    dispose: vi.fn(),
    toDataURL: vi.fn(),
  },
  runtimeConfig: {
    scanUpload: {
      entryUrlTemplate: 'https://drive.example.com/scan-upload#s={spaceId}&f={folderId}&t={token}&p={purpose}',
      ttlSeconds: 600,
      pollIntervalMs: 1000,
      maxImageBytes: 1048576,
    },
  },
  t: (key: string, options?: { defaultValue?: string }) => options?.defaultValue ?? key,
}));

vi.mock('sdkwork-knowledgebase-pc-core', () => ({
  isKnowledgebaseApiAvailable: () => mocks.isAvailable(),
  useKnowledgebaseRuntimeConfig: () => runtimeConfig,
}));

vi.mock('react-i18next', () => ({
  useTranslation: () => ({ t }),
}));

vi.mock('qrcode', () => ({
  default: { toDataURL: mocks.toDataURL },
}));

vi.mock('../../services/knowledgeFileUploadService', () => ({
  resolvePrimaryKnowledgebaseKbId: () => mocks.kbId(),
}));

vi.mock('../../services/knowledgeScanUploadService', () => ({
  createKnowledgeScanUploadSession: mocks.create,
  waitForKnowledgeScanUpload: mocks.wait,
  disposeKnowledgeScanUploadSession: mocks.dispose,
}));

import { WechatScanModal } from '../WechatScanModal';
import type { KnowledgeScanUploadResult } from '../../services/knowledgeScanUploadService';

const session = {
  kbId: 'kb-1',
  purpose: 'cover' as const,
  spaceId: 'space-1',
  folderId: 'folder-1',
  shareLinkId: 'link-1',
  shareToken: 'token-1',
  entryUrl: 'https://drive.example.com/scan-upload#s=space-1&f=folder-1&t=token-1&p=cover',
  expiresAtEpochMs: Date.now() + 600_000,
};

const result = {
  nodeId: 'node-1',
  fileName: 'photo.png',
  contentType: 'image/png',
  dataUrl: 'data:image/png;base64,AAA',
};

type OnUploaded = (
  result: KnowledgeScanUploadResult,
) => void | { keepSession?: boolean } | Promise<void | { keepSession?: boolean }>;

function renderModal(overrides: { isOpen?: boolean; onUploaded?: OnUploaded } = {}) {
  return render(
    <WechatScanModal
      isOpen={overrides.isOpen ?? true}
      purpose="cover"
      onClose={vi.fn()}
      onUploaded={overrides.onUploaded ?? (() => undefined)}
    />,
  );
}

describe('WechatScanModal', () => {
  beforeEach(() => {
    mocks.isAvailable.mockReset().mockReturnValue(true);
    mocks.kbId.mockReset().mockReturnValue('kb-1');
    mocks.create.mockReset().mockResolvedValue(session);
    mocks.wait.mockReset().mockResolvedValue(result);
    mocks.dispose.mockReset().mockResolvedValue(undefined);
    mocks.toDataURL.mockReset().mockResolvedValue('data:image/png;base64,QR');
  });

  it('creates a session, shows the QR and retires the session after pickup', async () => {
    const onUploadedMock = vi.fn(async (_result: KnowledgeScanUploadResult) => undefined);
    let resolveWait: (value: unknown) => void = () => {};
    mocks.wait.mockImplementation(() => new Promise((resolve) => {
      resolveWait = resolve;
    }));
    renderModal({ onUploaded: (result) => onUploadedMock(result) });

    await waitFor(() => expect(mocks.create).toHaveBeenCalledTimes(1));
    expect(mocks.create.mock.calls[0][0]).toMatchObject({ kbId: 'kb-1', purpose: 'cover' });
    await screen.findByAltText('QR');
    resolveWait(result);
    await waitFor(() => expect(onUploadedMock).toHaveBeenCalledWith(result));
    await waitFor(() => expect(mocks.dispose).toHaveBeenCalledTimes(1));
  });

  it('keeps the session when the caller still references the folder', async () => {
    const onUploadedMock = vi.fn(async (_result: KnowledgeScanUploadResult) => ({ keepSession: true }));
    renderModal({ onUploaded: (uploaded) => onUploadedMock(uploaded) });

    await waitFor(() => expect(onUploadedMock).toHaveBeenCalledWith(result));
    await waitFor(() => expect(mocks.wait).toHaveBeenCalledTimes(1));
    expect(mocks.dispose).not.toHaveBeenCalled();
  });

  it('fails closed when no knowledge base session is available', async () => {
    mocks.isAvailable.mockReturnValue(false);
    renderModal();

    await screen.findByText('未配置扫码上传服务，或当前未登录知识库。');
    expect(mocks.create).not.toHaveBeenCalled();
  });

  it('reports an expired QR instead of hanging', async () => {
    mocks.wait.mockResolvedValue(null);
    renderModal();

    await screen.findByText('二维码已过期，请重新发起扫码上传。');
    expect(mocks.dispose).toHaveBeenCalledTimes(1);
  });
});
