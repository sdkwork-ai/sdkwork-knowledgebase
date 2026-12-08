import React, { Suspense, useState, useEffect, useCallback, useRef, lazy } from 'react';
import { Share2, Pin, Sparkles, Music, Video, FileText, Code, Image as ImageIcon, Save } from 'lucide-react';
import { Tabs } from './components/Tabs';
import { SaveStatusPill } from './components/SaveStatusPill';
import { DocumentMeta, KnowledgeBase, FolderNode } from './services/document';
import { useTranslation } from 'react-i18next';
import { TiptapEditor } from './TiptapEditor';
import type { KnowledgeDocumentSaveStatus } from './hooks/useKnowledgeBaseDocumentPersistence';
// Monaco (via CodeEditorPanel) is by far the heaviest dependency in this
// package and is only needed for `code` documents; lazy-loading it keeps the
// main knowledgebase chunk inside its size budget.
const CodeEditorPanel = lazy(() =>
  import('./CodeEditorPanel').then((module) => ({ default: module.CodeEditorPanel })),
);
import { useHydratedViewerDocument } from './hooks/useHydratedViewerDocument';
import { AiAssistantPanel } from './AiAssistantPanel';
import { AssetLibraryModal } from './components/AssetLibraryModal';
import { applyAssistantTextToEditor } from './services/editorAgentApplication';
import { sanitizeEditorHtml } from '@sdkwork/sdkwork-knowledgebase-pc-commons/htmlSanitizer';
import {
  isKnowledgebaseWorkspaceAiEnabled,
  type KnowledgebaseWorkspaceMode} from './workspaceMode';

const MediaViewer = React.lazy(async () => {
  const module = await import('./MediaViewer');
  return { default: module.MediaViewer };
});

const PdfViewer = React.lazy(async () => {
  const module = await import('./PdfViewer');
  return { default: module.PdfViewer };
});

export interface EditorPanelProps {
  activeKb: KnowledgeBase | null;
  activeDoc: DocumentMeta | null;
  openDocs?: DocumentMeta[];
  onSelectDoc?: (doc: DocumentMeta) => void;
  onCloseDoc?: (docId: string) => void;
  onCloseOthers?: (docId: string) => void;
  onCloseToRight?: (docId: string) => void;
  onCloseAll?: () => void;
  onTitleChange?: (docId: string, title: string) => void;
  docContent: string;
  /** True while the active document's content request is in flight. */
  isDocLoading?: boolean;
  loadingDocs: boolean;
  isAIOpen: boolean;
  onToggleAI: () => void;
  onContentChange: (content: string) => void;
  onPublishDoc: (doc: DocumentMeta) => void;
  onUpdateDocs?: () => void;
  docs?: (FolderNode | DocumentMeta)[];
  aiWidth?: number;
  isDraggingAi?: boolean;
  onMouseDownDragAi?: () => void;
  publishEnabled?: boolean;
  workspaceMode?: KnowledgebaseWorkspaceMode;
  /** Save lifecycle of the active text document, shown beside the manual save
   * button. Absent for surfaces that do not own document persistence. */
  saveStatus?: KnowledgeDocumentSaveStatus;
  /** True while the active document has edits that are not persisted yet. */
  hasPendingEdits?: boolean;
  /** Flush the active document's buffered content immediately (retry too). */
  onSaveNow?: () => void;
  /** Conflict recovery: overwrite the server copy with the local content. */
  onOverwriteActive?: () => void;
  /** Focuses the title input on mount (Notion-style new-note flow). */
  autoFocusTitle?: boolean;
}

const getTabIcon = (type: string) => {
  switch (type) {
    case 'pdf':
      return <FileText size={13} className="text-rose-500 shrink-0" />;
    case 'code':
      return <Code size={13} className="text-orange-500 shrink-0" />;
    case 'image':
      return <ImageIcon size={13} className="text-blue-500 shrink-0" />;
    case 'video':
      return <Video size={13} className="text-sky-500 shrink-0" />;
    case 'audio':
      return <Music size={13} className="text-fuchsia-500 shrink-0" />;
    case 'richtext':
    case 'markdown':
      return <FileText size={13} className="text-emerald-500 shrink-0" />;
    default:
      return <FileText size={13} className="text-zinc-400 shrink-0" />;
  }
};

export function EditorPanel({
  activeKb,
  activeDoc,
  openDocs = [],
  onSelectDoc,
  onCloseDoc,
  onCloseOthers,
  onCloseToRight,
  onCloseAll,
  onTitleChange,
  docContent,
  isDocLoading = false,
  loadingDocs,
  isAIOpen,
  onToggleAI,
  onContentChange,
  onPublishDoc,
  onUpdateDocs,
  docs = [],
  aiWidth = 420,
  isDraggingAi = false,
  onMouseDownDragAi,
  publishEnabled = true,
  workspaceMode = 'standard',
  saveStatus,
  hasPendingEdits = false,
  onSaveNow,
  onOverwriteActive,
  autoFocusTitle = false}: EditorPanelProps) {
  const { t, i18n } = useTranslation('editor');
  const aiEnabled = isKnowledgebaseWorkspaceAiEnabled(workspaceMode);

  const [contextMenu, setContextMenu] = useState<{ x: number, y: number, docId: string, docTitle: string } | null>(null);

  // Asset Library State
  const [assetLibraryOpen, setAssetLibraryOpen] = useState(false);
  const [assetLibraryTab, setAssetLibraryTab] = useState<'image' | 'audio' | 'video'>('image');
  const [activeEditor, setActiveEditor] = useState<any>(null);
  const [transcribingDocs, setTranscribingDocs] = useState<Record<string, boolean>>({});
  const pdfViewDoc = useHydratedViewerDocument(activeDoc?.type === 'pdf' ? activeDoc : null);

  // Latest values for the stable transcription callbacks below: identity never
  // changes, so the media player's transcription effect cannot re-fire (and
  // duplicate speechToText calls) on every parent render.
  const activeDocRef = useRef(activeDoc);
  activeDocRef.current = activeDoc;
  const onContentChangeRef = useRef(onContentChange);
  onContentChangeRef.current = onContentChange;
  const transcribingDocIdRef = useRef<string | null>(null);

  const handleTranscribeStart = useCallback(() => {
    const docId = activeDocRef.current?.id ?? null;
    transcribingDocIdRef.current = docId;
    if (docId) {
      setTranscribingDocs(prev => ({ ...prev, [docId]: true }));
    }
  }, []);

  const handleTranscribeComplete = useCallback((text: string) => {
    const docId = transcribingDocIdRef.current;
    transcribingDocIdRef.current = null;
    if (docId) {
      setTranscribingDocs(prev => ({ ...prev, [docId]: false }));
    }
    // Deliver only when the transcription's document is still the active one;
    // a stale transcript must never land in the newly-active document.
    if (docId && text && activeDocRef.current?.id === docId) {
      onContentChangeRef.current(text);
    }
  }, []);

  const insertHtmlToEditor = (html: string) => {
    if (activeEditor && !activeEditor.isDestroyed && typeof activeEditor.chain === 'function') {
      try {
        activeEditor.chain().focus().insertContent(sanitizeEditorHtml(html)).run();
      } catch (e) {
        console.error('Failed to insert HTML to editor:', e);
      }
    }
  };

  /**
   * Apply one assistant reply to the live document.
   *
   * Replies are Markdown, so they are converted and sanitized first. `insert`
   * collapses the current selection and appends at its end; `replace` hands the
   * selection to TipTap so the selected range is rewritten in place.
   */
  const applyAssistantText = (text: string, mode: 'insert' | 'replace') => {
    applyAssistantTextToEditor(activeEditor, text, mode);
  };

  useEffect(() => {
    const handleCloseMenu = () => setContextMenu(null);
    window.addEventListener('click', handleCloseMenu);
    window.addEventListener('contextmenu', handleCloseMenu);
    return () => {
      window.removeEventListener('click', handleCloseMenu);
      window.removeEventListener('contextmenu', handleCloseMenu);
    };
  }, []);

  const handleTabContextMenu = (e: React.MouseEvent, doc: DocumentMeta) => {
    e.preventDefault();
    e.stopPropagation();
    setContextMenu({
      x: e.clientX,
      y: e.clientY,
      docId: doc.id,
      docTitle: doc.title
    });
  };

  const handleBarContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    setContextMenu({
      x: e.clientX,
      y: e.clientY,
      docId: '',
      docTitle: t('tabsBar', { ns: 'editor', defaultValue: '标签栏' })
    });
  };

  // Manual save applies to text documents only: media and PDF viewers have no
  // body persistence here, so showing the affordance for them would lie.
  const supportsTextSave = Boolean(
    onSaveNow
    && activeDoc
    && (activeDoc.type === 'richtext' || activeDoc.type === 'markdown' || activeDoc.type === 'code'),
  );

  return (
    <div className="flex-1 flex flex-col bg-white dark:bg-[var(--color-kb-editor)] overflow-hidden relative">
      {/* 1. VS Code-Style Tabs Bar with Scroll Buttons & Right Click Context Menu */}
      <Tabs 
        items={openDocs}
        activeId={activeDoc?.id}
        onSelect={onSelectDoc}
        onClose={(id) => onCloseDoc?.(id)}
        getTabIcon={getTabIcon}
        onContextMenu={handleTabContextMenu}
        onBarContextMenu={handleBarContextMenu}
        rightActions={
          <div className={`flex items-center h-[39px] px-3 gap-2 shrink-0 border-l border-zinc-200/80 dark:border-[var(--color-kb-panel-border)]/55 bg-zinc-50/50 dark:bg-black/10 select-none z-30 min-w-[190px] w-auto justify-end ${!publishEnabled && !aiEnabled && !supportsTextSave ? 'hidden' : ''}`}>
            {supportsTextSave && (
              <div className="flex items-center gap-2 shrink-0">
                <SaveStatusPill
                  status={saveStatus?.state ?? 'idle'}
                  lastSavedAt={saveStatus?.savedAt ?? null}
                  locale={i18n.language}
                  testIdPrefix="knowledgebase-pc-editor"
                  labels={{
                    saving: t('saveStatusSaving'),
                    saved: t('saveStatusSaved'),
                    savedAt: (time) => t('saveStatusSavedAt', { time }),
                    unsaved: t('saveStatusUnsaved'),
                    failed: t('saveStatusFailed'),
                    retry: t('saveStatusRetry'),
                    conflict: t('saveStatusConflict'),
                    overwrite: t('saveStatusOverwrite'),
                  }}
                  onRetry={() => onSaveNow?.()}
                  onOverwrite={() => onOverwriteActive?.()}
                />
                <button
                  type="button"
                  disabled={
                    !hasPendingEdits
                    || saveStatus?.state === 'saving'
                    // A conflicted buffer is resolved through the pill's
                    // overwrite action; a plain flush would be a silent no-op.
                    || saveStatus?.state === 'conflict'
                  }
                  onClick={() => onSaveNow?.()}
                  title={t('saveShortcutHint')}
                  aria-keyshortcuts="Control+S Meta+S"
                  className="flex items-center gap-1 px-2.5 py-1 rounded-lg border border-[var(--color-kb-panel-border)] text-[11.5px] font-medium text-[var(--color-kb-text)] hover:bg-[var(--color-kb-panel-hover)] transition-colors active:scale-95 disabled:opacity-40 disabled:cursor-not-allowed disabled:pointer-events-none"
                  data-testid="knowledgebase-pc-editor-save"
                >
                  <Save size={12} strokeWidth={2.5} />
                  {saveStatus?.state === 'saving' ? t('saveStatusSaving') : t('saveNow')}
                </button>
              </div>
            )}
            {publishEnabled && (
              <button
              type="button"
              disabled={!activeDoc}
              onClick={() => activeDoc && onPublishDoc(activeDoc)} 
              className="px-3 py-1 bg-[var(--color-kb-accent)] text-white text-[11.5px] font-bold rounded-lg hover:bg-[var(--color-kb-accent-hover)] transition-all active:scale-95 shadow-sm shrink-0 disabled:opacity-40 disabled:cursor-not-allowed disabled:pointer-events-none"
            >
              {t('publish')}
            </button>
            )}
            {aiEnabled && (
            <div className="flex items-center space-x-1 border border-zinc-200/80 dark:border-transparent bg-white dark:bg-black/20 p-0.5 rounded-lg shadow-sm shrink-0">
              <button 
                disabled
                className="p-1 text-zinc-400 dark:text-zinc-600 rounded-md cursor-not-allowed opacity-60"
                title={t('shareComingSoon', { defaultValue: '分享功能即将上线' })}
              >
                <Share2 size={13} strokeWidth={2.5} />
              </button>
              <button 
                disabled
                className="p-1 text-zinc-400 dark:text-zinc-600 rounded-md cursor-not-allowed opacity-60"
                title={t('pinComingSoon', { defaultValue: '置顶功能即将上线' })}
              >
                <Pin size={13} strokeWidth={2.5} />
              </button>
              <div className="w-px h-3 bg-zinc-200 dark:bg-zinc-800 mx-0.5"></div>
              <button 
                disabled={!activeDoc}
                onClick={onToggleAI} 
                className={`p-1 rounded-md transition-all ${isAIOpen && activeDoc ? 'bg-[var(--color-kb-panel-active)] text-[var(--color-kb-accent)] font-semibold' : 'hover:bg-zinc-100 hover:text-zinc-900 dark:hover:bg-white/10 dark:text-zinc-500 dark:hover:text-zinc-200'} disabled:opacity-30 disabled:pointer-events-none`}
                title={t('aiWritingAssistant', { defaultValue: 'AI 智能写作助手' })}
              >
                <Sparkles size={13} strokeWidth={2.5} />
              </button>
            </div>
            )}
          </div>
        }
      />

      {/* Context Menu Overlay Portal */}
      {contextMenu && (
        <div 
          className="fixed z-[9999] bg-[var(--color-kb-editor)] border border-[var(--color-kb-panel-border)] rounded-lg shadow-xl py-1.5 w-52 text-xs text-[var(--color-kb-text)] select-none animate-in fade-in duration-100"
          style={{ left: `${contextMenu.x}px`, top: `${contextMenu.y}px` }}
        >
          {contextMenu.docId ? (
            <>
              <div className="px-3 py-1.5 font-semibold text-[10px] text-[var(--color-kb-text-muted)] uppercase tracking-wider border-b border-[var(--color-kb-panel-border)]/40 mb-1 max-w-[200px] truncate">
                {contextMenu.docTitle}
              </div>
              <button 
                type="button"
                onClick={() => { onCloseDoc?.(contextMenu.docId); setContextMenu(null); }}
                className="flex items-center w-full px-3 py-2 text-left hover:bg-[var(--color-kb-panel-hover)] hover:text-[var(--color-kb-text-heading)] transition-colors"
              >
                <span className="flex-1">{t('closeTab', { ns: 'editor' })}</span>
                <span className="text-[10px] text-[var(--color-kb-text-muted)] ml-auto">Ctrl+W</span>
              </button>
              <button 
                type="button"
                onClick={() => { onCloseOthers?.(contextMenu.docId); setContextMenu(null); }}
                className="flex items-center w-full px-3 py-2 text-left hover:bg-[var(--color-kb-panel-hover)] hover:text-[var(--color-kb-text-heading)] transition-colors"
              >
                <span className="flex-1">{t('closeOtherTabs', { ns: 'editor' })}</span>
              </button>
              <button 
                type="button"
                onClick={() => { onCloseToRight?.(contextMenu.docId); setContextMenu(null); }}
                className="flex items-center w-full px-3 py-2 text-left hover:bg-[var(--color-kb-panel-hover)] hover:text-[var(--color-kb-text-heading)] transition-colors"
              >
                <span className="flex-1">{t('closeTabsToRight', { ns: 'editor' })}</span>
              </button>
              <div className="h-px bg-[var(--color-kb-panel-border)]/40 my-1"></div>
              <button
                type="button"
                // Close-all only: selecting the right-clicked doc here would
                // kick off a content fetch that close-all immediately orphans.
                onClick={() => { onCloseAll?.(); setContextMenu(null); }}
                className="flex items-center w-full px-3 py-2 text-left text-red-500 hover:bg-red-500/10 transition-colors"
              >
                <span className="flex-1 font-medium">{t('closeAllTabs', { ns: 'editor' })}</span>
              </button>
              <button 
                type="button"
                onClick={() => { navigator.clipboard.writeText(contextMenu.docTitle); setContextMenu(null); }}
                className="flex items-center w-full px-3 py-2 text-left hover:bg-[var(--color-kb-panel-hover)] hover:text-[var(--color-kb-text-heading)] transition-colors"
              >
                <span className="flex-1">{t('copyTabTitle', { ns: 'editor' })}</span>
              </button>
            </>
          ) : (
            <>
              <div className="px-3 py-1.5 font-semibold text-[10px] text-[var(--color-kb-text-muted)] uppercase tracking-wider border-b border-[var(--color-kb-panel-border)]/40 mb-1 max-w-[200px] truncate">
                {contextMenu.docTitle}
              </div>
              <button 
                type="button"
                disabled={openDocs.length === 0}
                onClick={() => { onCloseAll?.(); setContextMenu(null); }}
                className={`flex items-center w-full px-3 py-2 text-left text-red-500 transition-colors ${openDocs.length > 0 ? 'hover:bg-red-500/10 cursor-pointer' : 'opacity-40 cursor-not-allowed'}`}
              >
                <span className="flex-1 font-medium">{t('closeAllTabs', { ns: 'editor' })}</span>
              </button>
            </>
          )}
        </div>
      )}

      {/* Main split workspace beneath the tabs bar */}
      <div className="flex-1 flex flex-row min-h-0 w-full overflow-hidden relative">
        {/* Left: Interactive Editor Area */}
        <div className="flex-1 flex flex-col min-h-0 overflow-hidden relative">
          {/* 3. Editor Content Container */}
          <div className="flex-1 flex flex-col min-h-0 overflow-hidden w-full">
            {activeDoc?.type === 'richtext' && (
              <div className="w-full h-full flex-col flex-1 min-h-0">
                <div className="w-full flex-1 flex flex-col min-h-0">
                  {isDocLoading ? (
                    <div className="animate-pulse flex space-x-4 p-8">
                      <div className="flex-1 space-y-6 py-1">
                        <div className="h-4 bg-[var(--color-kb-panel-border)] rounded w-3/4"></div>
                        <div className="space-y-3">
                          <div className="h-4 bg-[var(--color-kb-panel-border)] rounded"></div>
                          <div className="h-4 bg-[var(--color-kb-panel-border)] rounded w-5/6"></div>
                        </div>
                      </div>
                    </div>
                  ) : (
                    <TiptapEditor
                      key={activeDoc.id}
                      initialContent={docContent}
                      mode="richtext"
                      onChange={onContentChange}
                      docTitle={activeDoc.title}
                      onTitleChange={(newTitle) => onTitleChange?.(activeDoc.id, newTitle)}
                      onEditorReady={setActiveEditor}
                      kbId={activeKb?.id}
                      docId={activeDoc.id}
                      workspaceMode={workspaceMode}
                      parentFolderId={activeDoc.parentId}
                      autoFocusTitle={autoFocusTitle}
                      onOpenImageGallery={() => {
                        setAssetLibraryTab('image');
                        setAssetLibraryOpen(true);
                      }}
                      onAudioGallery={() => {
                        setAssetLibraryTab('audio');
                        setAssetLibraryOpen(true);
                      }}
                      onVideoGallery={() => {
                        setAssetLibraryTab('video');
                        setAssetLibraryOpen(true);
                      }}
                    />
                  )}
                </div>
              </div>
            )}

            {activeDoc?.type === 'markdown' && (
              <div className="w-full h-full flex flex-col p-0 flex-1 min-h-0">
                <div className="w-full flex-1 flex flex-col min-h-0">
                  {isDocLoading ? (
                    <div className="animate-pulse flex space-x-4 p-6">
                      <div className="flex-1 space-y-6 py-1">
                        <div className="h-4 bg-[var(--color-kb-panel-border)] rounded w-3/4"></div>
                        <div className="space-y-3">
                          <div className="h-4 bg-[var(--color-kb-panel-border)] rounded"></div>
                          <div className="h-4 bg-[var(--color-kb-panel-border)] rounded w-5/6"></div>
                        </div>
                      </div>
                    </div>
                  ) : (
                    <div className="w-full h-full flex-1 flex flex-col min-h-0">
                      <TiptapEditor
                        key={activeDoc.id}
                        initialContent={docContent}
                        mode="markdown"
                        onChange={onContentChange}
                        docTitle={activeDoc.title}
                        onTitleChange={(newTitle) => onTitleChange?.(activeDoc.id, newTitle)}
                        onEditorReady={setActiveEditor}
                        kbId={activeKb?.id}
                        docId={activeDoc.id}
                        workspaceMode={workspaceMode}
                        parentFolderId={activeDoc.parentId}
                        autoFocusTitle={autoFocusTitle}
                        onOpenImageGallery={() => {
                          setAssetLibraryTab('image');
                          setAssetLibraryOpen(true);
                        }}
                        onAudioGallery={() => {
                          setAssetLibraryTab('audio');
                          setAssetLibraryOpen(true);
                        }}
                        onVideoGallery={() => {
                          setAssetLibraryTab('video');
                          setAssetLibraryOpen(true);
                        }}
                      />
                    </div>
                  )}
                </div>
              </div>
            )}

            {activeDoc?.type === 'code' && (
              <React.Suspense
                fallback={
                  <div className="h-full w-full flex items-center justify-center text-[var(--color-kb-text-muted)] text-sm">
                    <div className="h-6 w-6 rounded-full border-2 border-blue-500 border-t-transparent animate-spin" />
                  </div>
                }
              >
                <CodeEditorPanel
                  key={activeDoc.id}
                  activeDoc={activeDoc}
                  docContent={docContent}
                  isDocLoading={isDocLoading}
                  onContentChange={onContentChange}
                />
              </React.Suspense>
            )}

            {/* The id guard prevents one frame of rendering the PREVIOUS pdf
                while the hydration hook still holds the old doc on switch. */}
            {activeDoc?.type === 'pdf' && pdfViewDoc?.id === activeDoc.id && (
              <React.Suspense fallback={<div className="h-full w-full bg-[var(--color-kb-editor)]" />}>
                <PdfViewer activeDoc={pdfViewDoc} />
              </React.Suspense>
            )}

            {activeDoc && ['image', 'video', 'audio', 'music', 'file'].includes(activeDoc.type) && (
              <React.Suspense fallback={<div className="h-full w-full bg-[var(--color-kb-editor)]" />}>
                <MediaViewer
                  activeDoc={activeDoc}
                  docContent={docContent}
                  activeKb={activeKb}
                  onUpdateDocs={onUpdateDocs}
                  onContentChange={(content) => {
                    onContentChange(content);
                  }}
                  isTranscribing={!!transcribingDocs[activeDoc.id]}
                  onTranscribeStart={handleTranscribeStart}
                  onTranscribeComplete={handleTranscribeComplete}
                  onTitleChange={(newTitle) => {
                    if (onTitleChange) {
                      onTitleChange(activeDoc.id, newTitle);
                    }
                  }}
                  workspaceMode={workspaceMode}
                />
              </React.Suspense>
            )}

            {!activeDoc && !loadingDocs && (
              <div className="w-full flex-1 flex flex-col items-center justify-center bg-[var(--color-kb-panel)]/[0.03] min-h-0 select-none">
                <div className="w-24 h-24 rounded-3xl bg-[var(--color-kb-editor)] flex items-center justify-center mb-6 border border-[var(--color-kb-panel-border)]/40 shadow-[0_8px_30px_rgba(0,0,0,0.04)] relative">
                  <div className="absolute inset-0 bg-gradient-to-br from-[var(--color-kb-panel-hover)] to-transparent rounded-3xl opacity-50"></div>
                  <div className="relative z-10 flex items-center justify-center">
                    <FileText size={40} className="text-[var(--color-kb-text-muted)] opacity-60" strokeWidth={1} />
                    <Sparkles size={16} className="text-[var(--color-kb-accent)] absolute -top-1 -right-2 opacity-80" />
                  </div>
                </div>
                <h3 className="text-[18px] font-medium text-[var(--color-kb-text-heading)] mb-2 tracking-wide">
                  {t('noFileSelected', { ns: 'editor' })}
                </h3>
                <p className="text-[14px] text-[var(--color-kb-text-muted)] max-w-xs text-center leading-relaxed">
                  {t('selectDocForPreviewEdit', { ns: 'editor' })}
                </p>
              </div>
            )}
          </div>
        </div>

        {/* Right: AI Assistant Workspace Panel */}
        {aiEnabled && isAIOpen && (
          <AiAssistantPanel 
            aiWidth={aiWidth}
            isDraggingAi={isDraggingAi}
            onMouseDownDrag={onMouseDownDragAi!}
            onClose={onToggleAI}
            docContent={docContent}
            docs={docs}
            activeDoc={activeDoc}
            activeKbId={activeKb?.id}
            headerHeightClass="h-[40px]"
            workspaceMode={workspaceMode}
            onApplyAssistantText={applyAssistantText}
          />
        )}
      </div>

      <AssetLibraryModal
        isOpen={assetLibraryOpen}
        onClose={() => setAssetLibraryOpen(false)}
        initialTab={assetLibraryTab}
        title={t('selectMaterialToInsert', { ns: 'editor' })}
        kbId={activeKb?.id}
        onSelect={(item) => {
          // Escape `&` and `"` so titles/URLs cannot break out of the attribute
          // or inject entities into the inserted media markup.
          const escapeHtmlAttr = (value: string) => value.replace(/&/g, '&amp;').replace(/"/g, '&quot;');
          const safeUrl = escapeHtmlAttr(item.url);
          const safeTitle = escapeHtmlAttr(item.title);
          if (item.type === 'image') {
            insertHtmlToEditor(`<p><img src="${safeUrl}" alt="${safeTitle}" style="border-radius: 12px; max-width: 100%; margin: 16px 0; border: 1px solid var(--color-kb-panel-border);" /></p>`);
          } else if (item.type === 'video') {
            insertHtmlToEditor(`<video src="${safeUrl}" controls></video>`);
          } else if (item.type === 'audio') {
            insertHtmlToEditor(`<audio src="${safeUrl}" controls></audio>`);
          }
          setAssetLibraryOpen(false);
        }}
      />
    </div>
  );
}
