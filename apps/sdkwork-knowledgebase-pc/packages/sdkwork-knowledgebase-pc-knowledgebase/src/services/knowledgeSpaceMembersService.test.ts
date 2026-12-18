import { describe, expect, it, vi } from 'vitest';
import { configureKnowledgebaseAppSdk } from 'sdkwork-knowledgebase-pc-core';

import { buildPartialMemberSyncPayload, syncKnowledgeSpaceMembers } from './knowledgeSpaceMembersService';

const member = (email: string, role: 'admin' | 'editor' | 'viewer' = 'viewer') => ({
  name: email.split('@')[0],
  email,
  role,
  avatar: '',
});

describe('buildPartialMemberSyncPayload', () => {
  it('preserves baseline members that were never loaded in the UI', () => {
    const baseline = [member('alice@company.com'), member('bob@company.com'), member('carol@company.com')];
    const ui = [member('alice@company.com', 'editor')];
    const loaded = new Set(['alice@company.com']);

    const { desired, previous } = buildPartialMemberSyncPayload(ui, baseline, loaded);

    expect(previous).toEqual(baseline);
    expect(desired.map((entry) => entry.email).sort()).toEqual([
      'alice@company.com',
      'bob@company.com',
      'carol@company.com',
    ]);
    expect(desired.find((entry) => entry.email === 'alice@company.com')?.role).toBe('editor');
  });

  it('revokes only loaded members removed from the UI', () => {
    const baseline = [member('alice@company.com'), member('bob@company.com')];
    const ui = [member('alice@company.com')];
    const loaded = new Set(['alice@company.com', 'bob@company.com']);

    const { desired } = buildPartialMemberSyncPayload(ui, baseline, loaded);

    expect(desired.map((entry) => entry.email)).toEqual(['alice@company.com']);
  });

  it('includes newly added UI members', () => {
    const baseline = [member('alice@company.com')];
    const ui = [member('alice@company.com'), member('new@company.com', 'admin')];
    const loaded = new Set(['alice@company.com']);

    const { desired } = buildPartialMemberSyncPayload(ui, baseline, loaded);

    expect(desired).toHaveLength(2);
    expect(desired.find((entry) => entry.email === 'new@company.com')?.role).toBe('admin');
  });
});

describe('syncKnowledgeSpaceMembers', () => {
  it('keeps each authorized role when adding or changing a member', async () => {
    const create = vi.fn(async (_spaceId: string, _request: unknown) => ({}));
    const remove = vi.fn(async () => ({}));
    configureKnowledgebaseAppSdk({
      client: { knowledge: { spaces: { members: { create, delete: remove } } } } as never,
      setTokenManager() {},
    });

    await syncKnowledgeSpaceMembers('385771306836033536', [
      member('viewer@company.com', 'viewer'),
      member('editor@company.com', 'editor'),
      member('admin@company.com', 'admin'),
    ], [
      member('viewer@company.com', 'editor'),
      member('removed@company.com', 'viewer'),
    ]);

    expect(create.mock.calls.map(call => call[1])).toEqual([
      { subjectType: 'user', subjectId: 'viewer@company.com', role: 'reader' },
      { subjectType: 'user', subjectId: 'editor@company.com', role: 'writer' },
      { subjectType: 'user', subjectId: 'admin@company.com', role: 'owner' },
    ]);
    expect(remove).toHaveBeenCalledTimes(1);
    expect(remove).toHaveBeenCalledWith('385771306836033536', { subjectType: 'user', subjectId: 'removed@company.com' });
  });
});
