import { isBlank, trim } from '@sdkwork/utils';
import { requireDriveApiClient } from 'sdkwork-knowledgebase-pc-core';

import { resolveKnowledgeDriveSpaceId } from './knowledgeDriveBrowserService';
import { normalizeDriveNodePage, readDriveNode } from './knowledgeDriveSdkResponse';

/**
 * Scan-to-upload session used by the WeChat article surfaces (cover and
 * in-editor images).
 *
 * The desktop editor owns the target Drive space, so a session is: one
 * temporary folder in that space plus one short-lived `writer` share link on
 * it. The QR code carries the share token in the configured landing URL; the
 * phone uploads through it (the Drive H5 surface, or the WeChat mini program)
 * and the desktop polls the folder for the resulting image node. The share
 * link grants write access to exactly that folder until it expires, which is
 * why the folder is per-session and cleaned up afterwards.
 */

/** Which editor surface asked for the upload. */
export type KnowledgeScanUploadPurpose = 'cover' | 'editor-image';

/** A live scan-to-upload session. */
export interface KnowledgeScanUploadSession {
  kbId: string;
  purpose: KnowledgeScanUploadPurpose;
  /** Drive space that owns the temporary folder. */
  spaceId: string;
  /** Temporary folder the phone writes into. */
  folderNodeId: string;
  /** Share link id, deleted when the session ends. */
  shareLinkId: string;
  /** Share token embedded in the landing URL; never persisted. */
  token: string;
  /** Landing URL the QR code encodes. */
  entryUrl: string;
  /** Epoch milliseconds after which the share link stops accepting uploads. */
  expiresAtEpochMs: number;
}

export interface CreateKnowledgeScanUploadSessionInput {
  kbId: string;
  purpose: KnowledgeScanUploadPurpose;
  /** Landing URL template; `{token}` is replaced with the encoded share token. */
  entryUrlTemplate: string;
  /** Share-link lifetime in seconds. */
  ttlSeconds: number;
  /** Injectable clock for deterministic tests. */
  now?: () => number;
  /** Injectable id generator for deterministic tests. */
  createId?: () => string;
}

/** Uploaded image the phone produced, as seen by the desktop. */
export interface KnowledgeScanUploadResult {
  nodeId: string;
  dataUrl: string;
  contentType: string;
  sizeBytes: number;
}

/** Default ceiling for the image the desktop reads back (matches Drive's image preview bound). */
export const KNOWLEDGE_SCAN_UPLOAD_MAX_IMAGE_BYTES = 20 * 1024 * 1024;

/** Temporary folder prefix; keeps scan sessions recognizable in the Drive tree. */
export const KNOWLEDGE_SCAN_UPLOAD_FOLDER_PREFIX = '微信扫码上传';

/** Scan session folders older than this are swept before a new session. */
export const KNOWLEDGE_SCAN_UPLOAD_STALE_AGE_MS = 24 * 60 * 60 * 1000;

/**
 * Timestamp embedded in a scan session folder name, or null for other nodes.
 * @param nodeName - Drive node name.
 * @returns the creation epoch milliseconds recorded in the name.
 */
export function parseKnowledgeScanUploadFolderTimestamp(nodeName: string): number | null {
  const prefix = `${KNOWLEDGE_SCAN_UPLOAD_FOLDER_PREFIX}-`;
  if (!nodeName.startsWith(prefix)) {
    return null;
  }
  const separator = nodeName.lastIndexOf('-');
  if (separator < 0) {
    return null;
  }
  const timestamp = Number(nodeName.slice(separator + 1));
  return Number.isFinite(timestamp) && timestamp > 0 ? timestamp : null;
}

/**
 * Delete scan session folders left behind by a closed or crashed editor.
 *
 * The dialog deletes its folder on every exit path, but a browser crash skips
 * that path. Running a bounded sweep before creating the next session keeps the
 * knowledge base tree free of stale "微信扫码上传" folders. Every failure is
 * swallowed: cleanup must never block a new session.
 * @param kbId - knowledge base whose Drive space should be swept.
 * @param options - age threshold and injectable clock.
 * @returns how many stale folders were deleted.
 */
export async function cleanupStaleKnowledgeScanUploadFolders(
  kbId: string,
  options: { maxAgeMs?: number; now?: () => number } = {},
): Promise<number> {
  const now = options.now ?? (() => Date.now());
  const maxAgeMs = options.maxAgeMs ?? KNOWLEDGE_SCAN_UPLOAD_STALE_AGE_MS;
  let spaceId: string;
  try {
    spaceId = await resolveKnowledgeDriveSpaceId(kbId);
  } catch {
    return 0;
  }
  let deleted = 0;
  let cursor: string | undefined;
  for (let pageIndex = 0; pageIndex < 5; pageIndex += 1) {
    let page;
    try {
      page = normalizeDriveNodePage(
        await requireDriveApiClient().drive.nodes.list(spaceId, {
          pageSize: '100',
          ...(cursor === undefined ? {} : { cursor }),
        }),
      );
    } catch {
      return deleted;
    }
    for (const node of page.items) {
      if (node.nodeType !== 'folder') {
        continue;
      }
      const createdAt = parseKnowledgeScanUploadFolderTimestamp(node.nodeName);
      if (createdAt === null || now() - createdAt < maxAgeMs) {
        continue;
      }
      try {
        await requireDriveApiClient().drive.nodes.delete(node.id);
        deleted += 1;
      } catch {
        // Another cleanup path may have removed it already.
      }
    }
    if (!page.hasMore || !page.nextCursor) {
      break;
    }
    cursor = page.nextCursor;
  }
  return deleted;
}

/**
 * Fill the landing URL template with the session values.
 * Supported placeholders: `{token}`, `{spaceId}`, `{folderId}`, `{purpose}`.
 * @param template - configured URL containing at least `{token}`.
 * @param values - session values to substitute.
 * @returns the QR payload, or an empty string when no template is configured.
 */
export function buildKnowledgeScanUploadEntryUrl(
  template: string,
  values: { token: string; spaceId?: string; folderId?: string; purpose?: string },
): string {
  const configured = trim(template);
  if (isBlank(configured) || isBlank(values.token)) {
    return '';
  }
  const replacements: Record<string, string> = {
    token: encodeURIComponent(values.token),
    spaceId: encodeURIComponent(values.spaceId ?? ''),
    folderId: encodeURIComponent(values.folderId ?? ''),
    purpose: encodeURIComponent(values.purpose ?? ''),
  };
  return Object.entries(replacements).reduce(
    (url, [key, value]) => url.split(`{${key}}`).join(value),
    configured,
  );
}

/** Deployment-owned scan upload entry, as published by the Drive app API. */
export interface KnowledgeScanUploadDeploymentConfig {
  entryMode: 'h5' | 'miniprogram';
  landingUrlTemplate?: string;
  miniProgramLandingUrlTemplate?: string;
  ttlSeconds: number;
  maxImageBytes: number;
}

/**
 * Read the Drive deployment's scan-upload entry.
 *
 * The landing URL points at the Drive web app, which only the Drive deployment
 * knows; reading it here keeps the desktop client free of a duplicated
 * deployment URL. Failures fall back to the runtime configuration so an older
 * Drive deployment still works with an explicitly configured template.
 * @returns the published entry, or null when the deployment does not publish one.
 */
export async function getKnowledgeScanUploadDeploymentConfig(): Promise<KnowledgeScanUploadDeploymentConfig | null> {
  try {
    const response = await requireDriveApiClient().drive.scanUpload.config.retrieve();
    const ttlSeconds = Number(response.ttlSeconds);
    const maxImageBytes = Number(response.maxImageBytes);
    const landingUrlTemplate = trim(response.landingUrlTemplate ?? '');
    const miniProgramLandingUrlTemplate = trim(response.miniProgramLandingUrlTemplate ?? '');
    return {
      entryMode: response.entryMode === 'miniprogram' ? 'miniprogram' : 'h5',
      ...(isBlank(landingUrlTemplate) ? {} : { landingUrlTemplate }),
      ...(isBlank(miniProgramLandingUrlTemplate) ? {} : { miniProgramLandingUrlTemplate }),
      ttlSeconds: Number.isFinite(ttlSeconds) && ttlSeconds > 0 ? ttlSeconds : 600,
      maxImageBytes: Number.isFinite(maxImageBytes) && maxImageBytes > 0
        ? maxImageBytes
        : KNOWLEDGE_SCAN_UPLOAD_MAX_IMAGE_BYTES,
    };
  } catch {
    return null;
  }
}

/**
 * Create the temporary folder and the writer share link the QR code encodes.
 * @param input - knowledge base, purpose, landing URL template and TTL.
 * @returns the session, including the token and the QR landing URL.
 */
export async function createKnowledgeScanUploadSession(
  input: CreateKnowledgeScanUploadSessionInput,
): Promise<KnowledgeScanUploadSession> {
  const now = input.now ?? (() => Date.now());
  const createId = input.createId ?? createRandomId;
  const deployment = await getKnowledgeScanUploadDeploymentConfig();
  const entryUrlTemplate = resolveEntryUrlTemplate(input, deployment);
  if (isBlank(entryUrlTemplate) || !entryUrlTemplate.includes('{token}')) {
    throw new Error('扫码上传入口地址未配置：请在运行时配置中设置包含 {token} 的落地 URL。');
  }
  const ttlSeconds = deployment?.ttlSeconds ?? input.ttlSeconds;

  const spaceId = await resolveKnowledgeDriveSpaceId(input.kbId);
  // A crashed editor can leave an old session folder behind; sweep before the
  // new one so the knowledge base tree stays clean. Best effort by design.
  try {
    await cleanupStaleKnowledgeScanUploadFolders(input.kbId, { now });
  } catch {
    // Sweeping is housekeeping; a failure must not block a new session.
  }
  const drive = requireDriveApiClient();
  const folder = readDriveNode(
    await drive.drive.nodes.folders.create({
      spaceId,
      nodeName: `${KNOWLEDGE_SCAN_UPLOAD_FOLDER_PREFIX}-${input.purpose}-${now()}`,
    }),
  );
  const expiresAtEpochMs = now() + Math.max(60, ttlSeconds) * 1000;
  const shareLink = await drive.drive.shareLinks.create(folder.id, {
    id: createId(),
    role: 'writer',
    expiresAtEpochMs: String(expiresAtEpochMs),
  });
  const token = trim(shareLink.token ?? '');
  if (isBlank(token)) {
    await deleteSessionArtifacts(spaceId, folder.id, shareLink.id);
    throw new Error('扫码上传会话创建失败：未获得分享凭证。');
  }
  return {
    kbId: input.kbId,
    purpose: input.purpose,
    spaceId,
    folderNodeId: folder.id,
    shareLinkId: shareLink.id,
    token,
    entryUrl: buildKnowledgeScanUploadEntryUrl(entryUrlTemplate, {
      token,
      spaceId,
      folderId: folder.id,
      purpose: input.purpose,
    }),
    expiresAtEpochMs,
  };
}

/**
 * Find the first image the phone uploaded into the session folder.
 * @param session - live scan session.
 * @returns the node id and content type, or null while nothing has landed.
 */
export async function findKnowledgeScanUploadNode(
  session: KnowledgeScanUploadSession,
): Promise<{ nodeId: string; contentType: string } | null> {
  const page = normalizeDriveNodePage(
    await requireDriveApiClient().drive.nodes.list(session.spaceId, {
      parentNodeId: session.folderNodeId,
      pageSize: '100',
    }),
  );
  for (const node of page.items) {
    if (node.nodeType === 'folder') {
      continue;
    }
    const contentType = typeof node.contentType === 'string' ? node.contentType : '';
    if (contentType !== '' && !contentType.toLowerCase().startsWith('image/')) {
      continue;
    }
    return { nodeId: node.id, contentType: contentType || 'image/jpeg' };
  }
  return null;
}

/**
 * Read the uploaded image back as a data URL the existing cover cropper accepts.
 * @param nodeId - Drive node id reported by {@link findKnowledgeScanUploadNode}.
 * @param maxBytes - read ceiling; the desktop downsizes afterwards.
 * @returns the image bytes and their media type.
 */
export async function readKnowledgeScanUploadImage(
  nodeId: string,
  maxBytes: number = KNOWLEDGE_SCAN_UPLOAD_MAX_IMAGE_BYTES,
): Promise<{ dataUrl: string; contentType: string; sizeBytes: number }> {
  const content = await requireDriveApiClient().drive.nodes.content.retrieve(nodeId, {
    encoding: 'base64',
    maxBytes,
  });
  const contentType = trim(content.contentType ?? '') || 'image/jpeg';
  const sizeBytes = Number(content.sizeBytes ?? '0');
  return {
    dataUrl: `data:${contentType};base64,${content.content}`,
    contentType,
    sizeBytes: Number.isFinite(sizeBytes) ? sizeBytes : 0,
  };
}

/**
 * Poll the session folder until the phone's image appears.
 * @param session - live scan session.
 * @param options - abort signal, poll interval and progress callback.
 * @returns the uploaded image, or null when the signal aborts or the session expires.
 */
export async function waitForKnowledgeScanUpload(
  session: KnowledgeScanUploadSession,
  options: {
    signal?: AbortSignal;
    intervalMs?: number;
    now?: () => number;
  } = {},
): Promise<KnowledgeScanUploadResult | null> {
  const now = options.now ?? (() => Date.now());
  const intervalMs = Math.max(500, options.intervalMs ?? 2000);
  while (!options.signal?.aborted) {
    if (now() > session.expiresAtEpochMs) {
      return null;
    }
    const found = await findKnowledgeScanUploadNode(session);
    if (found !== null) {
      const image = await readKnowledgeScanUploadImage(found.nodeId);
      return { nodeId: found.nodeId, ...image };
    }
    await delay(intervalMs, options.signal);
  }
  return null;
}

/**
 * Delete the share link and the temporary folder. Every failure is swallowed:
 * cleanup must never turn a completed upload into an error for the user.
 * @param session - session to retire.
 */
export async function disposeKnowledgeScanUploadSession(
  session: KnowledgeScanUploadSession,
): Promise<void> {
  await deleteSessionArtifacts(session.spaceId, session.folderNodeId, session.shareLinkId);
}

async function deleteSessionArtifacts(
  spaceId: string,
  folderNodeId: string,
  shareLinkId: string,
): Promise<void> {
  void spaceId;
  const drive = (() => {
    try {
      return requireDriveApiClient();
    } catch {
      return null;
    }
  })();
  if (drive === null) {
    return;
  }
  try {
    await drive.drive.shareLinks.delete(shareLinkId);
  } catch {
    // The link may already be gone; the folder delete below still runs.
  }
  try {
    await drive.drive.nodes.delete(folderNodeId);
  } catch {
    // Temporary folder cleanup is best effort; Drive's upload sweep is the backstop.
  }
}

/**
 * Pick the landing URL template for the configured entry mode.
 * The Drive deployment wins; the runtime configuration is the fallback.
 */
function resolveEntryUrlTemplate(
  input: CreateKnowledgeScanUploadSessionInput,
  deployment: KnowledgeScanUploadDeploymentConfig | null,
): string {
  const configured = trim(input.entryUrlTemplate);
  if (deployment === null) {
    return configured;
  }
  if (deployment.entryMode === 'miniprogram') {
    return deployment.miniProgramLandingUrlTemplate
      ?? deployment.landingUrlTemplate
      ?? configured;
  }
  return deployment.landingUrlTemplate ?? configured;
}

function createRandomId(): string {
  const cryptoApi = globalThis.crypto;
  if (cryptoApi !== undefined && typeof cryptoApi.randomUUID === 'function') {
    return cryptoApi.randomUUID();
  }
  return `scan-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`;
}

function delay(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    if (signal?.aborted) {
      resolve();
      return;
    }
    const timer = setTimeout(finish, ms);
    const onAbort = () => finish();
    function finish(): void {
      clearTimeout(timer);
      signal?.removeEventListener('abort', onAbort);
      resolve();
    }
    signal?.addEventListener('abort', onAbort, { once: true });
  });
}
