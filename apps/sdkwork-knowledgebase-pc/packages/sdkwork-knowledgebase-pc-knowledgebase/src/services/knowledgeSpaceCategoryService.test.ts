import { describe, expect, it } from 'vitest';
import { configureKnowledgebaseAppSdk } from 'sdkwork-knowledgebase-pc-core';

import {
  createKnowledgeSpaceCategory,
  deleteKnowledgeSpaceCategory,
  listKnowledgeSpaceCategories,
  spaceCategoryLabelKey,
  updateKnowledgeSpaceCategory,
  type KnowledgeSpaceCategoryUi,
} from './knowledgeSpaceCategoryService';

function category(
  id: string,
  code: string,
  name: string,
  sortOrder: number,
  isSystem = false,
): KnowledgeSpaceCategoryUi {
  return {
    id,
    uuid: `uuid-${id}`,
    code,
    name,
    description: null,
    sortOrder,
    isSystem,
  };
}

describe('knowledgeSpaceCategoryService', () => {
  it('loads every category page and sorts by sortOrder', async () => {
    const listCalls: Array<{ cursor?: string; pageSize?: number }> = [];
    const pageOne = {
      items: [
        category('3', 'poetry', 'Poetry', 30, true),
        category('1', 'general', 'General', 0, true),
      ],
      pageInfo: { mode: 'cursor', nextCursor: 'next-page', hasMore: true },
    };
    const pageTwo = {
      items: [category('2', 'briefing', 'Briefing', 10)],
      pageInfo: { mode: 'cursor', nextCursor: null, hasMore: false },
    };
    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          spaceCategories: {
            list: async (params?: { cursor?: string; pageSize?: number }) => {
              listCalls.push(params ?? {});
              return params?.cursor === 'next-page' ? pageTwo : pageOne;
            },
          },
        },
      } as never,
      setTokenManager() {},
    });

    const categories = await listKnowledgeSpaceCategories();
    expect(categories.map((item) => item.code)).toEqual([
      'general',
      'briefing',
      'poetry',
    ]);
    expect(listCalls).toEqual([
      { pageSize: 200 },
      { cursor: 'next-page', pageSize: 200 },
    ]);
  });

  it('forwards create update and delete calls to the generated SDK', async () => {
    const calls: Array<Record<string, unknown>> = [];
    const created = category('9', 'briefing', 'Briefing', 200);
    configureKnowledgebaseAppSdk({
      client: {
        knowledge: {
          spaceCategories: {
            create: async (body: Record<string, unknown>) => {
              calls.push({ operation: 'create', body });
              return created;
            },
            update: async (categoryId: string, body: Record<string, unknown>) => {
              calls.push({ operation: 'update', categoryId, body });
              return { ...created, name: 'Team Briefing', sortOrder: 5 };
            },
            delete: async (categoryId: string) => {
              calls.push({ operation: 'delete', categoryId });
            },
          },
        },
      } as never,
      setTokenManager() {},
    });

    await expect(
      createKnowledgeSpaceCategory({ code: 'briefing', name: 'Briefing', sortOrder: 200 }),
    ).resolves.toMatchObject({ id: '9', code: 'briefing' });
    await expect(
      updateKnowledgeSpaceCategory('9', { name: 'Team Briefing', sortOrder: 5 }),
    ).resolves.toMatchObject({ name: 'Team Briefing', sortOrder: 5 });
    await expect(deleteKnowledgeSpaceCategory('9')).resolves.toBeUndefined();

    expect(calls).toEqual([
      {
        operation: 'create',
        body: { code: 'briefing', name: 'Briefing', sortOrder: 200 },
      },
      {
        operation: 'update',
        categoryId: '9',
        body: { name: 'Team Briefing', sortOrder: 5 },
      },
      {
        operation: 'delete',
        categoryId: '9',
      },
    ]);
  });

  it('derives stable i18n keys for built-in and custom category codes', () => {
    expect(spaceCategoryLabelKey('general')).toBe('categoryGeneral');
    expect(spaceCategoryLabelKey('custom-briefing')).toBe('categoryCustomBriefing');
  });
});
