import type { DriveUploaderProfile, SdkworkDriveAppClient } from 'sdkwork-knowledgebase-pc-core';
import { formatBytes } from '@sdkwork/utils';
import {
  createDriveNodesImagePreviewReader,
  createDriveUploadImageService,
} from '@sdkwork/drive-upload-image-core';
import {
  KNOWLEDGEBASE_PC_ATTACHMENT_UPLOAD,
  KNOWLEDGEBASE_PC_AUDIO_UPLOAD,
  KNOWLEDGEBASE_PC_DOCUMENT_UPLOAD,
  KNOWLEDGEBASE_PC_IMAGE_UPLOAD,
  KNOWLEDGEBASE_PC_TEXT_UPLOAD,
  KNOWLEDGEBASE_PC_VIDEO_UPLOAD,
  getKnowledgebaseAppSdkClient,
  getKnowledgebaseDriveAppSdkClient,
  getKnowledgebaseTenantId,
  isKnowledgebaseDriveApiAvailable,
  isKnowledgebaseApiAvailable,
  KnowledgebaseErrorCodes,
  parseKnowledgeSpaceId,
  readRegisteredSpaces,
  requireDriveApiClient,
  throwKnowledgebaseError,
} from 'sdkwork-knowledgebase-pc-core';

import type { DocumentMeta } from './document';
import { ensureDriveFolderPath } from './knowledgeDriveBrowserService';
import { invalidateKnowledgeBrowserNodeCacheForKbIds } from './knowledgeBrowserListService';
import { resolveKnowledgeBrowserParentDriveNodeId } from './knowledgeBrowserParentResolver';
import { resolveDriveNodeDownloadUrl } from './knowledgeDriveMediaService';

const MAX_TEXT_BYTES = 512 * 1024;
/**
 * Client-side guard for the main upload flow: Drive uploads are chunked and
 * resumable, but a pre-upload size check keeps multi-GB mistakes out of the
 * queue and gives the user immediate feedback instead of a long-running
 * upload. Server-side Drive constraints remain authoritative.
 */
const MAX_UPLOAD_FILE_BYTES = 4 * 1024 * 1024 * 1024;
const TEXT_EXTENSIONS = new Set([
  '.md',
  '.markdown',
  '.txt',
  '.json',
  '.yaml',
  '.yml',
  '.toml',
  '.csv',
  '.ts',
  '.tsx',
  '.js',
  '.jsx',
  '.py',
  '.java',
  '.go',
  '.rs',
  '.html',
  '.htm',
  '.css',
  '.xml',
]);

export interface KnowledgeFileUploadFailure {
  fileName: string;
  message: string;
}

function spaceIdFromKbId(kbId: string): string {
  return parseKnowledgeSpaceId(kbId);
}

function inferDocumentType(
  file: File,
  overrideType?: DocumentMeta['type'],
): DocumentMeta['type'] {
  if (overrideType) {
    return overrideType;
  }
  if (file.type.startsWith('image/')) {
    return 'image';
  }
  if (file.type.startsWith('video/')) {
    return 'video';
  }
  if (file.type.startsWith('audio/')) {
    return 'audio';
  }
  if (file.type === 'application/pdf' || file.name.toLowerCase().endsWith('.pdf')) {
    return 'pdf';
  }
  if (file.name.toLowerCase().endsWith('.md')) {
    return 'markdown';
  }
  if (/\.(ts|js|jsx|tsx|html|htm|css|json|xml|py|java|cpp|c|go|rs|php|rb|swift|kt|sql|sh|yaml|yml)$/i.test(file.name)) {
    return 'code';
  }
  return 'file';
}

function isTextIngestible(file: File): boolean {
  if (file.size > MAX_TEXT_BYTES) {
    return false;
  }
  const lower = file.name.toLowerCase();
  const dot = lower.lastIndexOf('.');
  if (dot < 0) {
    return false;
  }
  return TEXT_EXTENSIONS.has(lower.slice(dot));
}

/**
 * Resolves the declared upload profile for a picked file.
 *
 * The returned value is the declaration-derived profile code, not a bare
 * literal: DRIVE_SPEC.md §18.3 requires every declared value consumed at a call
 * site to come from the declaration, so that the gate validating
 * `specs/upload.declaration.json` actually governs what is sent on the wire.
 */
function inferUploaderProfile(file: File): DriveUploaderProfile {
  if (file.type.startsWith('image/')) {
    return KNOWLEDGEBASE_PC_IMAGE_UPLOAD.uploadProfileCode;
  }
  if (file.type.startsWith('video/')) {
    return KNOWLEDGEBASE_PC_VIDEO_UPLOAD.uploadProfileCode;
  }
  if (file.type.startsWith('audio/')) {
    return KNOWLEDGEBASE_PC_AUDIO_UPLOAD.uploadProfileCode;
  }
  if (isBinaryDocument(file)) {
    return KNOWLEDGEBASE_PC_DOCUMENT_UPLOAD.uploadProfileCode;
  }
  if (isTextIngestible(file)) {
    return KNOWLEDGEBASE_PC_TEXT_UPLOAD.uploadProfileCode;
  }
  return KNOWLEDGEBASE_PC_ATTACHMENT_UPLOAD.uploadProfileCode;
}

/**
 * Binary documents decoded server-side before chunking.
 *
 * Legacy `.doc`/`.ppt`/`.xls` are included so they receive the document profile
 * even though the extractor rejects them with a typed error (better than a
 * generic attachment silently never being indexed).
 */
const BINARY_DOCUMENT_EXTENSIONS = [
  '.pdf',
  '.docx',
  '.pptx',
  '.xlsx',
  '.doc',
  '.ppt',
  '.xls',
] as const;

let selectedUserSpaceId: string | undefined;
const uploadClient = (): SdkworkDriveAppClient | null => {
  if (!isKnowledgebaseApiAvailable() || !isKnowledgebaseDriveApiAvailable()) return null;
  const native = getKnowledgebaseDriveAppSdkClient().client;
  if (KNOWLEDGEBASE_PC_DOCUMENT_UPLOAD.appResourceIdKind !== 'entity' || selectedUserSpaceId === undefined) return native;
  // A spreading clone would drop the uploader's prototype methods
  // (uploadAvatar/uploadThumbnail/... are class methods on the Drive client).
  // Keep the live uploader and intercept only the profile-upload entry points
  // so every variant routes to the bound user space.
  const boundSpaceId = selectedUserSpaceId;
  const boundUploader = new Proxy(native.uploader, {
    get(target, property, receiver) {
      const value = Reflect.get(target, property, receiver);
      if (typeof value !== 'function') return value;
      return (...args: unknown[]) => {
        if (typeof property === 'string' && property.startsWith('upload')) {
          const requestIndex = property === 'uploadByProfile' ? 1 : 0;
          const request = args[requestIndex];
          if (request !== null && typeof request === 'object') {
            args[requestIndex] = { ...(request as Record<string, unknown>), spaceId: boundSpaceId };
          }
        }
        return Reflect.apply(value as (...callArgs: unknown[]) => unknown, target, args);
      };
    },
  });
  return new Proxy(native, {
    get(target, property, receiver) {
      if (property === 'uploader') return boundUploader;
      const value = Reflect.get(target, property, receiver);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
};

export function bindKnowledgebaseUploadSpace(spaceId: string): void {
  const normalized = parseKnowledgeSpaceId(spaceId);
  selectedUserSpaceId = normalized;
}

function isBinaryDocument(file: File): boolean {
  if (file.type === 'application/pdf') {
    return true;
  }
  const lower = file.name.toLowerCase();
  return BINARY_DOCUMENT_EXTENSIONS.some((extension) => lower.endsWith(extension));
}

function buildIdempotencyKey(spaceId: string, file: File, index: number): string {
  const raw = `pc-upload-${spaceId}-${file.name}-${file.size}-${file.lastModified}-${index}`;
  return raw.replace(/[^a-zA-Z0-9._-]/g, '-').slice(0, 128);
}

function resolveUploadTitle(file: File): string {
  const relativePath = (file as File & { webkitRelativePath?: string }).webkitRelativePath;
  if (relativePath && relativePath.includes('/')) {
    return relativePath.split('/').pop() || file.name;
  }
  return file.name;
}

async function resolveDriveSpaceId(spaceId: string): Promise<string> {
  const client = getKnowledgebaseAppSdkClient();
  const space = await client.client.knowledge.spaces.retrieve(spaceId);
  const driveSpaceId = space.driveSpaceId?.trim();
  if (!driveSpaceId) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.DRIVE_SPACE_MISSING);
  }
  return driveSpaceId;
}

function toDocumentMeta(
  kbId: string,
  file: File,
  documentId: number | string,
  title: string,
  type: DocumentMeta['type'],
  parentId?: string | null,
  driveIdentity?: { driveSpaceId: string; driveNodeId: string },
): DocumentMeta {
  return {
    id: String(documentId),
    title,
    type,
    kbId,
    parentId: parentId ?? null,
    updatedAt: new Date().toISOString(),
    author: 'Knowledgebase',
    size: formatBytes(file.size),
    ...(driveIdentity
      ? {
          driveUri: `drive://spaces/${driveIdentity.driveSpaceId}/nodes/${driveIdentity.driveNodeId}`,
          driveSpaceId: driveIdentity.driveSpaceId,
          driveNodeId: driveIdentity.driveNodeId,
        }
      : {}),
  };
}

async function ingestTextFile(
  spaceId: string,
  kbId: string,
  file: File,
  type: DocumentMeta['type'],
  index: number,
  parentId?: string | null,
  folderCache?: Map<string, string>,
): Promise<DocumentMeta> {
  const driveSpaceId = await resolveDriveSpaceId(spaceId);
  const resolvedParentId = await resolveUploadParentNodeId(
    kbId,
    driveSpaceId,
    file,
    parentId,
    folderCache ?? new Map<string, string>(),
  );
  return uploadBinaryThroughDrive(
    spaceId,
    kbId,
    file,
    type,
    index,
    parentId,
    folderCache,
    resolvedParentId,
  );
}

function resolveRelativeFolderPath(file: File): string | undefined {
  const relativePath = (file as File & { webkitRelativePath?: string }).webkitRelativePath?.trim();
  return relativePath && relativePath.includes('/') ? relativePath : undefined;
}

async function resolveUploadParentNodeId(
  kbId: string,
  driveSpaceId: string,
  file: File,
  parentId: string | null | undefined,
  folderCache: Map<string, string>,
): Promise<string | undefined> {
  const driveParentId = await resolveKnowledgeBrowserParentDriveNodeId(kbId, parentId);
  const relativePath = resolveRelativeFolderPath(file);
  if (!relativePath) {
    return driveParentId;
  }
  return ensureDriveFolderPath(driveSpaceId, driveParentId, relativePath, folderCache);
}

/** Structural slices of the Drive client the shared image service binds. */
type KnowledgebaseImageUploader = Parameters<typeof createDriveUploadImageService>[0]['uploader'];
type KnowledgebaseImageNodes = Parameters<typeof createDriveNodesImagePreviewReader>[0];

/**
 * Image-profile upload through the shared Drive image-upload service.
 *
 * The service binds the DECLARED image entry (`KNOWLEDGEBASE_PC_IMAGE_UPLOAD`,
 * `DRIVE_SPEC.md` §18.3) instead of hand-assembling the uploader request, and
 * retention travels from the declaration (`long_term`). It is created per call
 * because the explicit Drive target (§9.4: the knowledge-base space plus the
 * per-file resolved parent folder) is an option of the factory, not of a single
 * upload — construction is pure, so there is nothing to memoize beyond the SDK
 * client the callers already hold.
 */
async function uploadImageProfileThroughSharedService(
  driveClient: { uploader: KnowledgebaseImageUploader; drive: { nodes: KnowledgebaseImageNodes } },
  input: {
    file: File;
    title: string;
    appResourceId: string;
    driveSpaceId: string;
    parentNodeId?: string | undefined;
  },
): Promise<string> {
  const imageService = createDriveUploadImageService({
    uploader: driveClient.uploader,
    declaration: KNOWLEDGEBASE_PC_IMAGE_UPLOAD,
    previewReader: createDriveNodesImagePreviewReader(driveClient.drive.nodes),
    spaceId: input.driveSpaceId,
    ...(input.parentNodeId === undefined ? {} : { parentNodeId: input.parentNodeId }),
  });
  // Type/content-name normalization matches the generic path: empty browser
  // MIME becomes absent, and the relative-path-derived title (not the raw
  // File.name) is what Drive records as the original file name.
  const value = await imageService.upload({
    file: {
      size: input.file.size,
      type: input.file.type || undefined,
      name: input.title,
      arrayBuffer: () => input.file.arrayBuffer(),
    },
    appResourceId: input.appResourceId,
  });
  const nodeId = value.metadata?.drive?.nodeId;
  if (!nodeId) {
    throw new Error('Drive image upload did not return a stable node identity.');
  }
  return nodeId;
}

async function uploadBinaryThroughDrive(
  spaceId: string,
  kbId: string,
  file: File,
  type: DocumentMeta['type'],
  index: number,
  parentId?: string | null,
  folderCache?: Map<string, string>,
  resolvedDriveParentId?: string | undefined,
): Promise<DocumentMeta> {
  if (!isKnowledgebaseDriveApiAvailable()) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.API_UNAVAILABLE_DRIVE);
  }

  const knowledgeClient = getKnowledgebaseAppSdkClient();
  const driveClient = uploadClient();
  if (!driveClient) throw new Error('Drive uploader client unavailable');
  const driveSpaceId = await resolveDriveSpaceId(spaceId);
  const title = resolveUploadTitle(file);
  const resolvedParentId = resolvedDriveParentId ?? await resolveUploadParentNodeId(
    kbId,
    driveSpaceId,
    file,
    parentId,
    folderCache ?? new Map<string, string>(),
  );

  const uploadProfile = inferUploaderProfile(file);
  const request = {
    file,
    appResourceType: KNOWLEDGEBASE_PC_DOCUMENT_UPLOAD.appResourceType,
    appResourceId: String(spaceId),
    scene: KNOWLEDGEBASE_PC_DOCUMENT_UPLOAD.scene,
    source: KNOWLEDGEBASE_PC_DOCUMENT_UPLOAD.source,
    spaceId: driveSpaceId,
    parentNodeId: resolvedParentId,
    uploadProfileCode: uploadProfile,
    originalFileName: title,
    contentType: file.type || undefined,
  };
  // The image profile rides the shared Drive image-upload service bound to the
  // declared image entry; every other profile keeps the generic composed
  // uploader path. Both branches return the uploaded Drive node id.
  const uploadNodeId = uploadProfile === KNOWLEDGEBASE_PC_IMAGE_UPLOAD.uploadProfileCode
    ? await uploadImageProfileThroughSharedService(driveClient, {
        file,
        title,
        appResourceId: String(spaceId),
        driveSpaceId,
        parentNodeId: resolvedParentId,
      })
    : (
        await driveClient!.uploader.upload(request)
      ).uploadItem.nodeId;

  const importResult = await knowledgeClient.client.knowledge.driveImports.create({
    spaceId,
    title,
    idempotencyKey: buildIdempotencyKey(spaceId, file, index),
    driveSpaceId,
    driveNodeId: uploadNodeId,
    language: null,
  });

  const meta = toDocumentMeta(
    kbId,
    file,
    importResult.document.id,
    importResult.document.title,
    type,
    parentId ?? null,
    { driveSpaceId, driveNodeId: uploadNodeId },
  );

  try {
    const url = await resolveDriveNodeDownloadUrl(uploadNodeId);
    if (url) {
      return { ...meta, url };
    }
  } catch {
    // Keep metadata without a transient download URL when Drive URL resolution fails.
  }

  return meta;
}

async function uploadSingleFile(
  spaceId: string,
  kbId: string,
  file: File,
  index: number,
  overrideType?: DocumentMeta['type'],
  parentId?: string | null,
  folderCache?: Map<string, string>,
): Promise<DocumentMeta> {
  const type = inferDocumentType(file, overrideType);
  if (isTextIngestible(file)) {
    return ingestTextFile(spaceId, kbId, file, type, index, parentId, folderCache);
  }
  return uploadBinaryThroughDrive(spaceId, kbId, file, type, index, parentId, folderCache);
}

export async function uploadKnowledgebaseFiles(
  files: File[],
  kbId: string,
  overrideType?: DocumentMeta['type'],
  parentId?: string | null,
): Promise<DocumentMeta[]> {
  const spaceId = spaceIdFromKbId(kbId);
  const results: DocumentMeta[] = [];
  const failures: KnowledgeFileUploadFailure[] = [];
  const folderCache = new Map<string, string>();

  for (let index = 0; index < files.length; index += 1) {
    const file = files[index];
    if (file.size > MAX_UPLOAD_FILE_BYTES) {
      failures.push({
        fileName: file.name,
        message: `File exceeds the ${formatBytes(MAX_UPLOAD_FILE_BYTES)} upload limit`,
      });
      continue;
    }
    try {
      results.push(
        await uploadSingleFile(spaceId, kbId, file, index, overrideType, parentId, folderCache),
      );
    } catch (error) {
      failures.push({
        fileName: file.name,
        message: error instanceof Error ? error.message : String(error),
      });
    }
  }

  if (results.length === 0 && failures.length > 0) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.OPERATION_FAILED, { cause: failures });
  }

  if (failures.length > 0) {
    console.warn(
      '[KnowledgeFileUploadService] partial upload failures',
      failures,
    );
  }

  if (results.length > 0) {
    invalidateKnowledgeBrowserNodeCacheForKbIds(kbId);
  }

  return results;
}

export function resolvePrimaryKnowledgebaseKbId(): string | null {
  const tenantId = getKnowledgebaseTenantId();
  if (!tenantId) {
    return null;
  }
  const spaces = readRegisteredSpaces(tenantId);
  if (spaces.length === 0) {
    return null;
  }
  return String(spaces[0].spaceId);
}

export async function uploadKnowledgebaseMediaUrl(
  file: File,
  mediaType: DocumentMeta['type'],
  kbId: string,
): Promise<string> {
  const uploaded = await uploadKnowledgebaseFiles([file], kbId, mediaType);
  const url = uploaded[0]?.url;
  if (!url) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.MEDIA_URL_UNRESOLVED);
  }
  return url;
}
