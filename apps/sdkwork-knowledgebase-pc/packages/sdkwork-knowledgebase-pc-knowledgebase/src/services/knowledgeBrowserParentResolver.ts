import type { KnowledgeBrowserNode } from 'sdkwork-knowledgebase-pc-core';
import { isBlank, trim } from '@sdkwork/utils';
import {
  KnowledgebaseErrorCodes,
  isKnowledgebaseDriveApiAvailable,
  parseKnowledgeSpaceId,
  requireDriveApiClient,
  requireKnowledgebaseAppSdkHttpClient,
  throwKnowledgebaseError,
} from 'sdkwork-knowledgebase-pc-core';

import {
  findKnowledgeBrowserNodeByDocumentId,
  getLoadedKnowledgeBrowserNodes,
  listKnowledgeBrowserNodesPage,
} from './knowledgeBrowserListService';
import { resolveDriveNodeId } from './knowledgeDriveDocumentMetadataService';
import {
  createKnowledgeDriveFolder,
  resolveKnowledgeDriveSpaceId,
} from './knowledgeDriveBrowserService';
import { normalizeDriveNodePage } from './knowledgeDriveSdkResponse';

function spaceIdFromKbId(kbId: string): string {
  return parseKnowledgeSpaceId(kbId);
}

function requireSdkClient() {
  return requireKnowledgebaseAppSdkHttpClient();
}

function normalizeKnowledgeMode(value: unknown): string {
  return typeof value === 'string' && value.trim() ? value.trim() : 'okf_bundle';
}

function parseOkfDocumentReference(reference: string): { conceptRowId: string } | null {
  const match = /^okf:[0-9]+:([0-9]+)$/.exec(reference.trim());
  if (!match || /^0+$/.test(match[1])) {
    return null;
  }
  // Ids stay canonical decimal text: `Number` would silently round ids past
  // 2^53 even when the value is only used for validation.
  return { conceptRowId: match[1] };
}

function isNumericDocumentReference(reference: string): boolean {
  const trimmed = reference.trim();
  return /^[0-9]+$/.test(trimmed) && !/^0+$/.test(trimmed);
}

function looksLikeDriveNodeId(reference: string): boolean {
  const trimmed = reference.trim();
  if (/^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(trimmed)) {
    return true;
  }
  return /^dn[_-]/i.test(trimmed) || /^node[_-]/i.test(trimmed);
}

function findBrowserNodeByParentReference(
  nodes: KnowledgeBrowserNode[],
  parentReference: string,
  kbId: string,
): KnowledgeBrowserNode | null {
  return findKnowledgeBrowserNodeByDocumentId(nodes, parentReference, kbId)
    ?? nodes.find((candidate) => candidate.id === parentReference)
    ?? nodes.find((candidate) => candidate.driveNodeId === parentReference)
    ?? null;
}

const READ_ONLY_BROWSER_PERMISSIONS: KnowledgeBrowserNode['permissions'] = {
  canRead: true,
  canUpload: false,
  canRename: false,
  canMove: false,
  canDelete: false,
  canReview: false,
  canPublish: false,
};

function buildSyntheticFolderNode(driveNodeId: string, name: string): KnowledgeBrowserNode {
  return {
    id: driveNodeId,
    nodeType: 'folder',
    name,
    path: '',
    updatedAt: new Date().toISOString(),
    driveNodeId,
    permissions: READ_ONLY_BROWSER_PERMISSIONS,
  };
}

function throwParentFolderNotFound(parentReference: string): never {
  throwKnowledgebaseError(KnowledgebaseErrorCodes.PARENT_FOLDER_NOT_FOUND, {
    cause: parentReference,
  });
}

async function resolveDriveNodeIdFromNumericDocument(documentId: string): Promise<string | null> {
  try {
    const document = await requireSdkClient().knowledge.documents.retrieve(documentId);
    return trim(document.originalFileDriveNodeId ?? '') || null;
  } catch {
    return null;
  }
}

async function tryResolveDriveNodeIdFromReference(reference: string): Promise<string | null> {
  if (!looksLikeDriveNodeId(reference)) {
    return null;
  }
  if (!isKnowledgebaseDriveApiAvailable()) {
    return reference.trim();
  }

  const drive = requireDriveApiClient();
  const retrieve = (drive.drive.nodes as { retrieve?: (nodeId: string) => Promise<{ id: string }> }).retrieve;
  if (typeof retrieve !== 'function') {
    return reference.trim();
  }

  try {
    const node = await retrieve.call(drive.drive.nodes, reference.trim());
    return trim(node.id) || reference.trim();
  } catch {
    return reference.trim();
  }
}

async function resolveBrowserParentNode(
  kbId: string,
  parentReference: string,
): Promise<KnowledgeBrowserNode> {
  const trimmed = trim(parentReference ?? '');
  const spaceId = spaceIdFromKbId(kbId);
  const loadedNodes = getLoadedKnowledgeBrowserNodes(spaceId);

  const cached = findBrowserNodeByParentReference(loadedNodes, trimmed, kbId);
  if (cached) {
    return cached;
  }

  if (isNumericDocumentReference(trimmed)) {
    const driveNodeId = await resolveDriveNodeIdFromNumericDocument(trimmed);
    if (driveNodeId) {
      const byDriveNodeId = loadedNodes.find(
        (candidate) => candidate.driveNodeId === driveNodeId || candidate.id === driveNodeId,
      );
      if (byDriveNodeId) {
        return byDriveNodeId;
      }
      return buildSyntheticFolderNode(driveNodeId, trimmed);
    }
  }

  if (looksLikeDriveNodeId(trimmed)) {
    const driveNodeId = await tryResolveDriveNodeIdFromReference(trimmed);
    if (driveNodeId) {
      const byDriveNodeId = loadedNodes.find(
        (candidate) => candidate.driveNodeId === driveNodeId || candidate.id === driveNodeId,
      );
      if (byDriveNodeId) {
        return byDriveNodeId;
      }
      return buildSyntheticFolderNode(driveNodeId, trimmed);
    }
  }

  if (parseOkfDocumentReference(trimmed)) {
    throwParentFolderNotFound(trimmed);
  }

  throwParentFolderNotFound(trimmed);
}

export async function resolveKnowledgeBrowserParentDriveNodeId(
  kbId: string,
  parentReference: string | null | undefined,
): Promise<string | undefined> {
  if (isBlank(parentReference)) {
    return resolveKnowledgeBrowserFilesRootDriveNodeId(kbId);
  }

  const trimmed = trim(parentReference ?? '');

  if (isNumericDocumentReference(trimmed)) {
    const driveNodeId = await resolveDriveNodeIdFromNumericDocument(trimmed);
    if (!driveNodeId) {
      throwParentFolderNotFound(trimmed);
    }
    return driveNodeId;
  }

  if (looksLikeDriveNodeId(trimmed)) {
    const driveNodeId = await tryResolveDriveNodeIdFromReference(trimmed);
    if (driveNodeId) {
      return driveNodeId;
    }
  }

  const node = await resolveBrowserParentNode(kbId, trimmed);
  const driveNodeId = resolveDriveNodeId(node);
  if (!driveNodeId) {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.PARENT_DRIVE_NODE_MISSING, {
      cause: trimmed,
    });
  }

  return driveNodeId;
}

export async function resolveKnowledgeBrowserFilesRootDriveNodeId(
  kbId: string,
): Promise<string | undefined> {
  const spaceId = spaceIdFromKbId(kbId);
  const page = await listKnowledgeBrowserNodesPage(spaceId, null, {
    fresh: true,
    pageSize: 1,
    view: 'files',
  });
  if (page.parentId) {
    return page.parentId;
  }
  // Static resources belong to sources/raw, not the generated OKF view root.
  const driveSpaceId = await resolveKnowledgeDriveSpaceId(kbId);
  const space = await requireSdkClient().knowledge.spaces.retrieve(spaceId);
  if (normalizeKnowledgeMode(space.knowledgeMode) === 'okf_bundle') {
    throwKnowledgebaseError(KnowledgebaseErrorCodes.PARENT_DRIVE_NODE_MISSING, {
      cause: 'knowledge browser files root',
    });
  }
  const drive = requireDriveApiClient();
  const folders = new Map<string | null, Awaited<ReturnType<typeof drive.drive.nodes.list>>['items']>();
  const foldersAt = async (parentId: string | undefined) => {
    const key = parentId ?? null;
    if (folders.has(key)) return folders.get(key)!;
    const items = [];
    let cursor: string | undefined;
    do {
      const page = normalizeDriveNodePage(await drive.drive.nodes.list(driveSpaceId, {
        ...(parentId ? { parentNodeId: parentId } : {}),
        pageSize: '100', ...(cursor ? { cursor } : {}),
      }));
      items.push(...page.items.filter(node => node.nodeType === 'folder'));
      cursor = page.hasMore && page.nextCursor ? page.nextCursor : undefined;
    } while (cursor);
    folders.set(key, items);
    return items;
  };
  const sources = (await foldersAt(undefined)).find(node => node.nodeName === 'sources');
  if (!sources) return undefined;
  const raw = (await foldersAt(sources.id)).find(node => node.nodeName === 'raw');
  if (raw) return raw.id;
  // A new non-OKF space may not have a sources/raw folder yet. The generic
  // Drive folder action uses its server ACL to create it in this space.
  try {
    return (await createKnowledgeDriveFolder({ kbId, nodeName: 'raw', parentDriveNodeId: sources.id })).driveNodeId;
  } catch {
    // Do not substitute another space or expose a guessed folder ID.
  }

  return undefined;
}

export async function resolveKnowledgeBrowserParentNodeId(
  kbId: string,
  parentReference: string | null | undefined,
): Promise<string | null> {
  if (isBlank(parentReference)) {
    return null;
  }

  const node = await resolveBrowserParentNode(kbId, trim(parentReference ?? ''));
  return node.id;
}
