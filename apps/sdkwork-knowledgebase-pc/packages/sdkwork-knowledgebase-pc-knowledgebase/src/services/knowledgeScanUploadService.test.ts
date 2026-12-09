import { beforeEach, describe, expect, it, vi } from 'vitest';

const driveMock = {
  drive: {
    nodes: {
      folders: { create: vi.fn() },
      list: vi.fn(),
      delete: vi.fn(),
      content: { retrieve: vi.fn() },
    },
    shareLinks: { create: vi.fn(), delete: vi.fn() },
  },
};
const scanUploadConfigMock = { retrieve: vi.fn() };

vi.mock('sdkwork-knowledgebase-pc-core', () => ({
  requireDriveApiClient: () => ({
    drive: {
      ...driveMock.drive,
      scanUpload: { config: scanUploadConfigMock },
    },
  }),
}));

const resolveSpaceMock = vi.fn(async (_kbId: string) => 'space-1');
vi.mock('./knowledgeDriveBrowserService', () => ({
  resolveKnowledgeDriveSpaceId: (kbId: string) => resolveSpaceMock(kbId),
}));

const {
  buildKnowledgeScanUploadEntryUrl,
  cleanupStaleKnowledgeScanUploadFolders,
  createKnowledgeScanUploadSession,
  disposeKnowledgeScanUploadSession,
  findKnowledgeScanUploadNode,
  parseKnowledgeScanUploadFolderTimestamp,
  readKnowledgeScanUploadImage,
} = await import('./knowledgeScanUploadService');

describe('knowledgeScanUploadService', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    resolveSpaceMock.mockResolvedValue('space-1');
    driveMock.drive.nodes.folders.create.mockResolvedValue({
      id: 'folder-1',
      spaceId: 'space-1',
      nodeName: '微信扫码上传-cover-1',
    });
    driveMock.drive.shareLinks.create.mockResolvedValue({
      id: 'share-1',
      token: 'token abc/1',
      role: 'writer',
      downloadCount: '0',
      lifecycleStatus: 'active',
      version: '1',
    });
  });

  it('encodes the share token into the configured landing URL', () => {
    expect(buildKnowledgeScanUploadEntryUrl('https://drive.test/scan-upload?t={token}', { token: 'a b/c' }))
      .toBe('https://drive.test/scan-upload?t=a%20b%2Fc');
    expect(buildKnowledgeScanUploadEntryUrl(
      'https://drive.test/scan-upload?t={token}&s={spaceId}&f={folderId}',
      { token: 'tok', spaceId: 'space-1', folderId: 'folder-1' },
    )).toBe('https://drive.test/scan-upload?t=tok&s=space-1&f=folder-1');
    expect(buildKnowledgeScanUploadEntryUrl('', { token: 'token' })).toBe('');
  });

  it('creates a writer share link on a per-session folder', async () => {
    const session = await createKnowledgeScanUploadSession({
      kbId: '42',
      purpose: 'cover',
      entryUrlTemplate: 'https://drive.test/scan-upload?t={token}&s={spaceId}&f={folderId}',
      ttlSeconds: 600,
      now: () => 1_700_000_000_000,
      createId: () => 'share-1',
    });

    expect(resolveSpaceMock).toHaveBeenCalledWith('42');
    expect(driveMock.drive.nodes.folders.create).toHaveBeenCalledWith({
      spaceId: 'space-1',
      nodeName: '微信扫码上传-cover-1700000000000',
    });
    expect(driveMock.drive.shareLinks.create).toHaveBeenCalledWith('folder-1', {
      id: 'share-1',
      role: 'writer',
      expiresAtEpochMs: '1700000600000',
    });
    expect(session).toMatchObject({
      spaceId: 'space-1',
      folderNodeId: 'folder-1',
      shareLinkId: 'share-1',
      entryUrl: 'https://drive.test/scan-upload?t=token%20abc%2F1&s=space-1&f=folder-1',
      expiresAtEpochMs: 1_700_000_600_000,
    });
  });

  it('refuses to create a session without a landing URL template', async () => {
    await expect(createKnowledgeScanUploadSession({
      kbId: '42',
      purpose: 'cover',
      entryUrlTemplate: '   ',
      ttlSeconds: 600,
    })).rejects.toThrow(/扫码上传入口地址未配置/);
    expect(driveMock.drive.nodes.folders.create).not.toHaveBeenCalled();
  });

  it('prefers the deployment landing template published by the Drive app API', async () => {
    scanUploadConfigMock.retrieve.mockResolvedValue({
      entryMode: 'miniprogram',
      landingUrlTemplate: 'https://drive.test/scan-upload#t={token}',
      miniProgramLandingUrlTemplate: 'https://mp.test/open#t={token}',
      ttlSeconds: '900',
      maxImageBytes: '1048576',
    });

    const session = await createKnowledgeScanUploadSession({
      kbId: '42',
      purpose: 'cover',
      entryUrlTemplate: 'https://fallback.test/scan-upload?t={token}',
      ttlSeconds: 600,
      now: () => 1_700_000_000_000,
      createId: () => 'share-1',
    });

    expect(session.entryUrl).toBe('https://mp.test/open#t=token%20abc%2F1');
    expect(session.expiresAtEpochMs).toBe(1_700_000_900_000);
    expect(driveMock.drive.shareLinks.create).toHaveBeenCalledWith('folder-1', {
      id: 'share-1',
      role: 'writer',
      expiresAtEpochMs: '1700000900000',
    });
  });

  it('returns the first image node and ignores folders and non-images', async () => {
    driveMock.drive.nodes.list.mockResolvedValue({
      items: [
        { id: 'folder-x', spaceId: 'space-1', nodeName: 'sub', nodeType: 'folder' },
        { id: 'node-txt', spaceId: 'space-1', nodeName: 'a.txt', nodeType: 'file', contentType: 'text/plain' },
        { id: 'node-img', spaceId: 'space-1', nodeName: 'a.jpg', nodeType: 'file', contentType: 'image/jpeg' },
      ],
      hasMore: false,
    });

    await expect(findKnowledgeScanUploadNode({
      kbId: '42',
      purpose: 'cover',
      spaceId: 'space-1',
      folderNodeId: 'folder-1',
      shareLinkId: 'share-1',
      token: 't',
      entryUrl: 'https://drive.test/?t=t',
      expiresAtEpochMs: 1,
    })).resolves.toEqual({ nodeId: 'node-img', contentType: 'image/jpeg' });
    expect(driveMock.drive.nodes.list).toHaveBeenCalledWith('space-1', {
      parentNodeId: 'folder-1',
      pageSize: '100',
    });
  });

  it('reads the uploaded image back as a data URL', async () => {
    driveMock.drive.nodes.content.retrieve.mockResolvedValue({
      nodeId: 'node-img',
      contentType: 'image/png',
      encoding: 'base64',
      content: 'QUJD',
      sizeBytes: '3',
    });

    await expect(readKnowledgeScanUploadImage('node-img')).resolves.toEqual({
      dataUrl: 'data:image/png;base64,QUJD',
      contentType: 'image/png',
      sizeBytes: 3,
    });
    expect(driveMock.drive.nodes.content.retrieve).toHaveBeenCalledWith('node-img', {
      encoding: 'base64',
      maxBytes: 20 * 1024 * 1024,
    });
  });

  it('deletes the share link before the temporary folder and swallows failures', async () => {
    driveMock.drive.shareLinks.delete.mockRejectedValue(new Error('gone'));
    driveMock.drive.nodes.delete.mockResolvedValue(undefined);

    await disposeKnowledgeScanUploadSession({
      kbId: '42',
      purpose: 'cover',
      spaceId: 'space-1',
      folderNodeId: 'folder-1',
      shareLinkId: 'share-1',
      token: 't',
      entryUrl: 'https://drive.test/?t=t',
      expiresAtEpochMs: 1,
    });

    expect(driveMock.drive.shareLinks.delete).toHaveBeenCalledWith('share-1');
    expect(driveMock.drive.nodes.delete).toHaveBeenCalledWith('folder-1');
  });

  it('parses the session timestamp out of scan folder names only', () => {
    expect(parseKnowledgeScanUploadFolderTimestamp('微信扫码上传-cover-1700000000000'))
      .toBe(1_700_000_000_000);
    expect(parseKnowledgeScanUploadFolderTimestamp('微信扫码上传-editor-image-1700000000000'))
      .toBe(1_700_000_000_000);
    expect(parseKnowledgeScanUploadFolderTimestamp('普通文件夹')).toBeNull();
    expect(parseKnowledgeScanUploadFolderTimestamp('微信扫码上传-cover')).toBeNull();
    expect(parseKnowledgeScanUploadFolderTimestamp('微信扫码上传-cover-abc')).toBeNull();
  });

  it('sweeps only stale scan session folders', async () => {
    driveMock.drive.nodes.list.mockResolvedValue({
      items: [
        { id: 'folder-stale', spaceId: 'space-1', nodeName: '微信扫码上传-cover-1000', nodeType: 'folder' },
        { id: 'folder-fresh', spaceId: 'space-1', nodeName: '微信扫码上传-cover-1700000000000', nodeType: 'folder' },
        { id: 'folder-other', spaceId: 'space-1', nodeName: '普通文件夹-1000', nodeType: 'folder' },
        { id: 'file-scan', spaceId: 'space-1', nodeName: '微信扫码上传-cover-1000', nodeType: 'file' },
      ],
      hasMore: false,
    });
    driveMock.drive.nodes.delete.mockResolvedValue(undefined);

    await expect(cleanupStaleKnowledgeScanUploadFolders('42', {
      maxAgeMs: 60_000,
      now: () => 1_700_000_000_000,
    })).resolves.toBe(1);

    expect(driveMock.drive.nodes.delete).toHaveBeenCalledWith('folder-stale');
    expect(driveMock.drive.nodes.delete).toHaveBeenCalledTimes(1);
  });

  it('stops sweeping when the space or listing is unavailable', async () => {
    resolveSpaceMock.mockRejectedValueOnce(new Error('no space'));
    await expect(cleanupStaleKnowledgeScanUploadFolders('42')).resolves.toBe(0);

    resolveSpaceMock.mockResolvedValue('space-1');
    driveMock.drive.nodes.list.mockRejectedValueOnce(new Error('offline'));
    await expect(cleanupStaleKnowledgeScanUploadFolders('42')).resolves.toBe(0);
  });
});
