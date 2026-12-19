import { describe, expect, it, vi } from 'vitest';
import { configureKnowledgebaseAppSdk } from 'sdkwork-knowledgebase-pc-core';
import type { KnowledgeEngineProviderBinding } from 'sdkwork-knowledgebase-pc-core';

import {
  loadKnowledgeSpaceProviderOptions,
  selectableKnowledgeProviderBindings,
  switchKnowledgeSpaceProvider,
} from './knowledgeSpaceProviderService';

function binding(overrides: Partial<KnowledgeEngineProviderBinding>): KnowledgeEngineProviderBinding {
  return {
    id: '1',
    uuid: '8a4f9d2c-1a5f-4f52-8e57-2a4d6c9e3f11',
    tenantId: '100001',
    organizationId: '7',
    spaceId: '42',
    implementationId: 'engine.knowledge.external.ragflow',
    remoteResourceType: 'knowledge_base',
    remoteResourceId: 'remote-1',
    lifecycleState: 'testing',
    capabilitySnapshot: ['health', 'search'],
    capabilitySnapshotVersion: '1',
    createdBy: 'user-1',
    updatedBy: 'user-1',
    createdAt: '2026-12-18T00:00:00Z',
    updatedAt: '2026-12-18T00:00:00Z',
    version: '2',
    ...overrides,
  };
}

describe('knowledge space provider service', () => {
  it('loads the provider catalog and one bounded page of space bindings through the app SDK', async () => {
    const providers = [
      {
        implementationId: 'engine.knowledge.okf.native',
        knowledgeMode: 'okf_bundle',
        displayName: 'OKF Bundle',
        agentProviderId: 'provider.knowledge.okf',
        native: true,
        capabilities: [],
      },
    ];
    const retrieve = vi.fn().mockResolvedValue({ providers });
    const list = vi.fn().mockResolvedValue({
      items: [binding({})],
      pageInfo: { mode: 'cursor', hasMore: false },
    });
    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          providerCatalog: { retrieve },
          spaces: { providerBindings: { list } },
        },
      },
    } as never);

    const options = await loadKnowledgeSpaceProviderOptions('42');

    expect(options.providers).toEqual(providers);
    expect(options.bindings).toHaveLength(1);
    expect(list).toHaveBeenCalledWith('42', { pageSize: 200 });
    expect(retrieve).toHaveBeenCalledTimes(1);
  });

  it('switches the space provider through spaces.provider.update without reshaping the request', async () => {
    const update = vi.fn().mockResolvedValue({
      spaceId: '42',
      knowledgeMode: 'external',
      implementationId: 'engine.knowledge.external.ragflow',
      displayName: 'RAGFlow',
      binding: binding({ lifecycleState: 'active' }),
      capabilities: ['health', 'search'],
    });
    configureKnowledgebaseAppSdk({
      client: { knowledge: { spaces: { provider: { update } } } },
    } as never);

    const request = {
      implementationId: 'engine.knowledge.external.ragflow',
      bindingId: '7',
      expectedBindingVersion: '2',
    };
    const selection = await switchKnowledgeSpaceProvider('42', request);

    expect(update).toHaveBeenCalledWith('42', request);
    expect(selection.binding?.lifecycleState).toBe('active');
  });

  it('offers only tested health/search bindings of the chosen implementation, active first', () => {
    const bindings = [
      binding({ id: '3', lifecycleState: 'draft' }),
      binding({ id: '4', lifecycleState: 'testing' }),
      binding({ id: '5', lifecycleState: 'failed' }),
      binding({ id: '6', lifecycleState: 'active' }),
      binding({ id: '7', lifecycleState: 'testing', capabilitySnapshot: ['health'] }),
      binding({
        id: '8',
        lifecycleState: 'testing',
        implementationId: 'engine.knowledge.external.dify',
      }),
      binding({ id: '9', lifecycleState: 'testing' }),
    ];

    const selectable = selectableKnowledgeProviderBindings(bindings, 'engine.knowledge.external.ragflow');

    expect(selectable.map((item) => item.id)).toEqual(['6', '4', '9']);
  });
});
