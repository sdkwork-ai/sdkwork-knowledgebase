import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  configureKnowledgebaseAppSdk,
  configureKnowledgebaseDriveAppSdk,
  setKnowledgebaseApiEnabled,
} from 'sdkwork-knowledgebase-pc-core';

import { uploadKnowledgebaseFiles } from './knowledgeFileUploadService';

afterEach(() => {
  setKnowledgebaseApiEnabled(false);
});

describe('uploadKnowledgebaseFiles', () => {
  it('uploads root files under the knowledge browser files root', async () => {
    const browserList = vi.fn(async () => ({
      spaceId: '42',
      driveSpaceId: 'drv-kb-001',
      parentId: 'node-raw-root',
      view: 'files',
      pageSize: 1,
      items: [],
      pageInfo: {
        mode: 'cursor',
        hasMore: false,
        nextCursor: null,
      },
    }));
    const upload = vi.fn(async () => ({
      uploadItem: {
        nodeId: 'node-uploaded-file',
      },
    }));
    const driveImportCreate = vi.fn(async (body: { title: string }) => ({
      document: {
        id: 'doc-1',
        title: body.title,
      },
    }));

    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          spaces: {
            retrieve: async () => ({
              id: '42',
              uuid: 'kb-42',
              name: 'Research',
              driveSpaceId: 'drv-kb-001',
              status: 'active',
              okfBundleInitialized: true,
              knowledgeMode: 'okf_bundle',
            }),
            browser: {
              list: browserList,
            },
          },
          driveImports: {
            create: driveImportCreate,
          },
        },
      } as never,
      setTokenManager() {
        // Test fake; token propagation is covered by pc-core SDK bootstrap tests.
      },
    });
    configureKnowledgebaseDriveAppSdk({
      client: {
        uploader: {
          upload,
        },
        drive: {
          nodes: {
            downloadUrls: {
              retrieve: async () => ({
                downloadUrl: null,
                signedSourceUrl: null,
              }),
            },
          },
        },
      } as never,
      setTokenManager() {
        // Test fake; token propagation is covered by pc-core SDK bootstrap tests.
      },
    });
    setKnowledgebaseApiEnabled(true);

    const file = {
      name: 'guide.pdf',
      type: 'application/pdf',
      size: 2048,
      lastModified: 1,
    } as File;

    await expect(uploadKnowledgebaseFiles([file], '42')).resolves.toHaveLength(1);

    expect(browserList).toHaveBeenCalledWith('42', {
      view: 'files',
      parentId: null,
      cursor: null,
      pageSize: 1,
    });
    expect(upload).toHaveBeenCalledWith(expect.objectContaining({
      spaceId: 'drv-kb-001',
      parentNodeId: 'node-raw-root',
      originalFileName: 'guide.pdf',
    }));
    expect(driveImportCreate).toHaveBeenCalledWith(expect.objectContaining({
      driveNodeId: 'node-uploaded-file',
      driveSpaceId: 'drv-kb-001',
      title: 'guide.pdf',
    }));
  });

  it('uses Drive uploader for root text files so original sources stay visible', async () => {
    const browserList = vi.fn(async () => ({
      spaceId: '42',
      driveSpaceId: 'drv-kb-001',
      parentId: 'node-raw-root',
      view: 'files',
      pageSize: 1,
      items: [],
      pageInfo: {
        mode: 'cursor',
        hasMore: false,
        nextCursor: null,
      },
    }));
    const upload = vi.fn(async () => ({
      uploadItem: {
        nodeId: 'node-uploaded-md',
      },
    }));
    const driveImportCreate = vi.fn(async (body: { title: string }) => ({
      document: {
        id: 'doc-md',
        title: body.title,
      },
    }));
    const ingestCreate = vi.fn(async () => ({
      id: 'ingest-md',
      state: 'succeeded',
    }));

    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          spaces: {
            retrieve: async () => ({
              id: '42',
              uuid: 'kb-42',
              name: 'Research',
              driveSpaceId: 'drv-kb-001',
              status: 'active',
              okfBundleInitialized: true,
              knowledgeMode: 'okf_bundle',
            }),
            browser: {
              list: browserList,
            },
          },
          driveImports: {
            create: driveImportCreate,
          },
          ingests: {
            create: ingestCreate,
          },
        },
      } as never,
      setTokenManager() {
        // Test fake; token propagation is covered by pc-core SDK bootstrap tests.
      },
    });
    configureKnowledgebaseDriveAppSdk({
      client: {
        uploader: {
          upload,
        },
        drive: {
          nodes: {
            downloadUrls: {
              retrieve: async () => ({
                downloadUrl: null,
                signedSourceUrl: null,
              }),
            },
          },
        },
      } as never,
      setTokenManager() {
        // Test fake; token propagation is covered by pc-core SDK bootstrap tests.
      },
    });
    setKnowledgebaseApiEnabled(true);

    const file = {
      name: 'notes.md',
      type: 'text/markdown',
      size: 64,
      lastModified: 1,
      text: async () => '# Notes',
    } as File;

    await expect(uploadKnowledgebaseFiles([file], '42')).resolves.toHaveLength(1);

    expect(upload).toHaveBeenCalledWith(expect.objectContaining({
      parentNodeId: 'node-raw-root',
      uploadProfileCode: 'text',
      originalFileName: 'notes.md',
    }));
    expect(driveImportCreate).toHaveBeenCalledWith(expect.objectContaining({
      driveNodeId: 'node-uploaded-md',
      title: 'notes.md',
    }));
    expect(ingestCreate).not.toHaveBeenCalled();
  });

  it('does not reuse the previous knowledge upload target after switching spaces', async () => {
    const upload = vi.fn(async (input: { originalFileName: string; spaceId: string; parentNodeId?: string }) => ({
      uploadItem: { nodeId: `node-${input.originalFileName}` },
    }));
    const ingest = vi.fn(async () => ({ job: { id: 'ingest-next', state: 'queued' } }));
    const driveImports = vi.fn(async (body: { driveSpaceId: string; title: string }) => ({
      document: { id: `doc-${body.title}`, title: body.title },
    }));
    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          spaces: {
            retrieve: async (spaceId: string) => ({
              id: spaceId, uuid: `kb-${spaceId}`, name: `Space ${spaceId}`,
              driveSpaceId: `drive-${spaceId}`, knowledgeMode: 'rag',
            }),
            browser: {
              list: vi.fn(async (spaceId: string) => ({
                spaceId, driveSpaceId: `drive-${spaceId}`, parentId: `raw-${spaceId}`,
                items: [], pageInfo: { mode: 'cursor', hasMore: false, nextCursor: null },
              })),
            },
          },
          driveImports: { create: driveImports },
          ingests: { create: ingest },
        },
      } as never,
      setTokenManager() {},
    });
    configureKnowledgebaseDriveAppSdk({
      client: { uploader: { upload } } as never,
      setTokenManager() {},
    });
    setKnowledgebaseApiEnabled(true);
    const files = ['one.md', 'two.md'].map(name => ({
      name, type: 'text/markdown', size: 64, lastModified: 1,
      text: async () => '# content',
    }) as File);

    await uploadKnowledgebaseFiles([files[0]!], '42');
    await uploadKnowledgebaseFiles([files[1]!], '43');

    expect(upload.mock.calls.map(([request]) => [request.spaceId, request.parentNodeId])).toEqual([
      ['drive-42', 'raw-42'], ['drive-43', 'raw-43'],
    ]);
    expect(driveImports.mock.calls.map(([request]) => [request.driveSpaceId, request.title])).toEqual([
      ['drive-42', 'one.md'], ['drive-43', 'two.md'],
    ]);
  });

  it('rejects an upload when the server has no space write grant without attempting a retry', async () => {
    const upload = vi.fn(async () => {
      throw Object.assign(new Error('subject does not have required access to the drive node'), {
        status: 403, code: 40301, traceId: 'upload-deny',
      });
    });
    const driveImport = vi.fn();
    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          spaces: {
            retrieve: async () => ({ id: '42', uuid: 'kb-42', driveSpaceId: 'drive-private', knowledgeMode: 'rag' }),
            browser: { list: async () => ({ spaceId: '42', driveSpaceId: 'drive-private', parentId: 'raw-42', items: [] }) },
          },
          driveImports: { create: driveImport },
        },
      } as never,
      setTokenManager() {},
    });
    configureKnowledgebaseDriveAppSdk({
      client: { uploader: { upload } } as never,
      setTokenManager() {},
    });
    setKnowledgebaseApiEnabled(true);
    const file = { name: 'guide.pdf', type: 'application/pdf', size: 2048 } as File;

    await expect(uploadKnowledgebaseFiles([file], '42')).rejects.toBeDefined();

    expect(upload).toHaveBeenCalledTimes(1);
    expect(driveImport).not.toHaveBeenCalled();
  });
});
