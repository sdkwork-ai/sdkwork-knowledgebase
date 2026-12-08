import { describe, expect, it, vi } from 'vitest';
import type { Editor } from '@tiptap/core';

// The sanitizer is DOM-backed and covered by the commons package; this suite
// exercises the editor application contract, so it stubs the sanitizer while
// keeping the script-stripping behaviour visible.
vi.mock('@sdkwork/sdkwork-knowledgebase-pc-commons/htmlSanitizer', () => ({
  sanitizeEditorHtml: (html: string) => html.replace(/<script[\s\S]*?<\/script>/giu, ''),
}));

import { applyAssistantTextToEditor } from './editorAgentApplication';

interface ChainCall {
  method: 'setTextSelection' | 'insertContent' | 'run';
  value?: unknown;
}

function fakeEditor(options: { destroyed?: boolean; selectionTo?: number } = {}) {
  const calls: ChainCall[] = [];
  const chain = {
    focus: () => chain,
    setTextSelection: (value: number) => {
      calls.push({ method: 'setTextSelection', value });
      return chain;
    },
    insertContent: (value: string) => {
      calls.push({ method: 'insertContent', value });
      return chain;
    },
    run: () => {
      calls.push({ method: 'run' });
      return true;
    },
  };
  const editor = {
    isDestroyed: options.destroyed ?? false,
    state: { selection: { to: options.selectionTo ?? 12 } },
    chain: () => chain,
  } as unknown as Editor;
  return { editor, calls };
}

describe('applying an assistant reply to the editor', () => {
  it('appends after the current selection and converts Markdown to sanitized HTML', () => {
    const { editor, calls } = fakeEditor({ selectionTo: 42 });

    expect(applyAssistantTextToEditor(editor, '新的**正文**', 'insert')).toBe(true);

    expect(calls[0]).toEqual({ method: 'setTextSelection', value: 42 });
    expect(calls[1].method).toBe('insertContent');
    expect(String(calls[1].value)).toContain('<strong>正文</strong>');
    expect(calls[2]).toEqual({ method: 'run' });
  });

  it('replaces the selection without collapsing it first', () => {
    const { editor, calls } = fakeEditor();

    expect(applyAssistantTextToEditor(editor, '替换后的内容', 'replace')).toBe(true);

    expect(calls.some((call) => call.method === 'setTextSelection')).toBe(false);
    expect(calls[0].method).toBe('insertContent');
  });

  it('strips unsafe markup from the converted reply', () => {
    const { editor, calls } = fakeEditor();

    expect(applyAssistantTextToEditor(editor, 'Hello <script>alert(1)</script>', 'replace')).toBe(true);

    const content = String(calls[0].value).toLowerCase();
    expect(content).toContain('hello');
    expect(content).not.toContain('<script');
  });

  it('does nothing for an empty reply or a destroyed editor', () => {
    const empty = fakeEditor();
    expect(applyAssistantTextToEditor(empty.editor, '   ', 'insert')).toBe(false);
    expect(empty.calls).toHaveLength(0);

    const destroyed = fakeEditor({ destroyed: true });
    expect(applyAssistantTextToEditor(destroyed.editor, '正文', 'insert')).toBe(false);
    expect(destroyed.calls).toHaveLength(0);

    expect(applyAssistantTextToEditor(null, '正文', 'insert')).toBe(false);
  });
});
