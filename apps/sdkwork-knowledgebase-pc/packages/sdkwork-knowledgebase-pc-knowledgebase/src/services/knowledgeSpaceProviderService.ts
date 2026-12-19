import type {
  KnowledgeEngineDescriptor,
  KnowledgeEngineProviderBinding,
  KnowledgeSpaceProviderSelection,
  UpdateKnowledgeSpaceProviderRequest,
} from 'sdkwork-knowledgebase-pc-core';
import { getKnowledgebaseAppSdkClient } from 'sdkwork-knowledgebase-pc-core';

const PROVIDER_BINDING_PAGE_SIZE = 200;

export interface KnowledgeSpaceProviderOptions {
  providers: KnowledgeEngineDescriptor[];
  bindings: KnowledgeEngineProviderBinding[];
}

export function isExternalKnowledgeProvider(provider: KnowledgeEngineDescriptor): boolean {
  return provider.knowledgeMode === 'external';
}

/**
 * A Provider binding is selectable only after it has been tested: activation
 * requires a tested health/search capability snapshot. Draft, failed and
 * disabled bindings remain visible in administration but cannot be chosen as
 * the space's active engine.
 */
export function isSelectableKnowledgeProviderBinding(
  binding: KnowledgeEngineProviderBinding,
): boolean {
  return (
    (binding.lifecycleState === 'testing' || binding.lifecycleState === 'active') &&
    binding.capabilitySnapshot.includes('health') &&
    binding.capabilitySnapshot.includes('search')
  );
}

/**
 * Returns the bindings of one external implementation that the space may
 * switch to. Active bindings sort first so the UI preselects the current
 * engine; the remaining bindings are stable by id.
 */
export function selectableKnowledgeProviderBindings(
  bindings: readonly KnowledgeEngineProviderBinding[],
  implementationId: string,
): KnowledgeEngineProviderBinding[] {
  return bindings
    .filter(
      (binding) =>
        binding.implementationId === implementationId &&
        isSelectableKnowledgeProviderBinding(binding),
    )
    .sort((left, right) => {
      const activeRank = Number(right.lifecycleState === 'active') - Number(left.lifecycleState === 'active');
      if (activeRank !== 0) {
        return activeRank;
      }
      return left.id.localeCompare(right.id);
    });
}

/**
 * Loads the Provider catalog and the bindings of one knowledge space through
 * the generated App SDK. The host injects the authenticated client; this
 * service never constructs HTTP clients or credential headers.
 */
export async function loadKnowledgeSpaceProviderOptions(
  spaceId: string,
): Promise<KnowledgeSpaceProviderOptions> {
  const client = getKnowledgebaseAppSdkClient().client;
  const [catalog, bindings] = await Promise.all([
    client.knowledge.providerCatalog.retrieve(),
    client.knowledge.spaces.providerBindings.list(spaceId, {
      pageSize: PROVIDER_BINDING_PAGE_SIZE,
    }),
  ]);
  return {
    providers: catalog.providers ?? [],
    bindings: bindings.items ?? [],
  };
}

/**
 * Switches the space's knowledge engine. The server enforces space Owner ACL
 * and, for external engines, activates an already-tested binding.
 */
export async function switchKnowledgeSpaceProvider(
  spaceId: string,
  request: UpdateKnowledgeSpaceProviderRequest,
): Promise<KnowledgeSpaceProviderSelection> {
  return getKnowledgebaseAppSdkClient().client.knowledge.spaces.provider.update(spaceId, request);
}
