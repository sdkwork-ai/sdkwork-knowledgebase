import { useEffect, useMemo, useState } from 'react';
import { isBlank } from '@sdkwork/utils';
import { X, Plus, GitBranch, FolderGit2, BookPlus, Loader2, Pencil, Trash2, Check } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import {
  DEFAULT_SPACE_CATEGORY_CODES,
  DocumentService,
  type KnowledgeSpaceCategoryUi,
} from './services/document';

export type CreateKbCategory = string;

export interface CreateKbModalProps {
  newKbTitle: string;
  setNewKbTitle: (val: string) => void;
  newKbType: 'team' | 'personal' | 'public';
  setNewKbType: (val: 'team' | 'personal' | 'public') => void;
  newKbCategory: CreateKbCategory;
  setNewKbCategory: (val: CreateKbCategory) => void;
  newKbIcon: string;
  setNewKbIcon: (val: string) => void;
  onCancel: () => void;
  onCreate: (gitUrl?: string, gitBranch?: string) => void;
}

const predefinedIcons = ['📘', '📗', '📕', '📙', '📓', '📁', '🌟', '🚀', '💡', '🔥', '⚙️', '📊'];

export function CreateKbModal({
  newKbTitle, setNewKbTitle,
  newKbType, setNewKbType,
  newKbCategory, setNewKbCategory,
  newKbIcon, setNewKbIcon,
  onCancel, onCreate
}: CreateKbModalProps) {
  const { t } = useTranslation(['kb', 'common']);
  
  const [creationMode, setCreationMode] = useState<'blank' | 'git'>('blank');
  const [gitUrl, setGitUrl] = useState('');
  const [gitBranch, setGitBranch] = useState('main');
  const [isImporting, setIsImporting] = useState(false);
  const [remoteCategories, setRemoteCategories] = useState<KnowledgeSpaceCategoryUi[] | null>(null);
  const [showCategoryManager, setShowCategoryManager] = useState(false);
  const [categoryBusy, setCategoryBusy] = useState(false);
  const [categoryError, setCategoryError] = useState<string | null>(null);
  const [newCategoryCode, setNewCategoryCode] = useState('');
  const [newCategoryName, setNewCategoryName] = useState('');
  const [editingCategoryId, setEditingCategoryId] = useState<string | null>(null);
  const [editingCategoryName, setEditingCategoryName] = useState('');
  const [editingCategorySortOrder, setEditingCategorySortOrder] = useState('0');

  useEffect(() => {
    let cancelled = false;
    void DocumentService.listSpaceCategories()
      .then((items) => {
        if (!cancelled && items.length > 0) {
          setRemoteCategories(items);
        }
      })
      .catch(() => {
        // Fall back to the built-in codes when the category catalog is unavailable.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const categoryOptions = useMemo<KnowledgeSpaceCategoryUi[]>(() => {
    if (remoteCategories && remoteCategories.length > 0) {
      return remoteCategories;
    }
    return DEFAULT_SPACE_CATEGORY_CODES.map((code, index) => ({
      id: '',
      uuid: '',
      code,
      name: code,
      description: null,
      sortOrder: index * 10,
      isSystem: true,
    }));
  }, [remoteCategories]);

  const categoryDisplayName = (category: KnowledgeSpaceCategoryUi): string => {
    const label = t(`category${category.code
      .split(/[-_]+/u)
      .filter(Boolean)
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
      .join('')}`, { defaultValue: category.name });
    return label;
  };

  const reloadCategories = async (): Promise<KnowledgeSpaceCategoryUi[]> => {
    const items = await DocumentService.listSpaceCategories();
    setRemoteCategories(items);
    return items;
  };

  const handleCreateCategory = async () => {
    const code = newCategoryCode.trim();
    const name = newCategoryName.trim();
    if (isBlank(code) || isBlank(name)) {
      return;
    }
    setCategoryBusy(true);
    setCategoryError(null);
    try {
      const nextSortOrder = categoryOptions.reduce(
        (max, category) => Math.max(max, category.sortOrder),
        -10,
      ) + 10;
      const created = await DocumentService.createSpaceCategory({
        code,
        name,
        sortOrder: nextSortOrder,
      });
      await reloadCategories();
      setNewCategoryCode('');
      setNewCategoryName('');
      setNewKbCategory(created.code);
    } catch (error) {
      setCategoryError(error instanceof Error ? error.message : t('categoryOperationFailed'));
    } finally {
      setCategoryBusy(false);
    }
  };

  const handleStartEditCategory = (category: KnowledgeSpaceCategoryUi) => {
    if (!category.id) {
      return;
    }
    setEditingCategoryId(category.id);
    setEditingCategoryName(category.name);
    setEditingCategorySortOrder(String(category.sortOrder));
    setCategoryError(null);
  };

  const handleUpdateCategory = async (categoryId: string) => {
    const name = editingCategoryName.trim();
    const sortOrder = Number.parseInt(editingCategorySortOrder, 10);
    if (isBlank(name) || !Number.isFinite(sortOrder)) {
      return;
    }
    setCategoryBusy(true);
    setCategoryError(null);
    try {
      await DocumentService.updateSpaceCategory(categoryId, { name, sortOrder });
      await reloadCategories();
      setEditingCategoryId(null);
    } catch (error) {
      setCategoryError(error instanceof Error ? error.message : t('categoryOperationFailed'));
    } finally {
      setCategoryBusy(false);
    }
  };

  const handleDeleteCategory = async (category: KnowledgeSpaceCategoryUi) => {
    if (!category.id || category.isSystem) {
      return;
    }
    setCategoryBusy(true);
    setCategoryError(null);
    try {
      await DocumentService.deleteSpaceCategory(category.id);
      await reloadCategories();
      if (newKbCategory === category.code) {
        setNewKbCategory('general');
      }
    } catch (error) {
      setCategoryError(error instanceof Error ? error.message : t('categoryOperationFailed'));
    } finally {
      setCategoryBusy(false);
    }
  };

  const handleCreate = async () => {
    if (creationMode === 'git') {
      setIsImporting(true);
      // Let the parent component handle the git logic
      onCreate(gitUrl, gitBranch);
    } else {
      onCreate();
    }
  };

  return (
    <div className="fixed inset-0 bg-zinc-950/40 z-[100] flex items-center justify-center backdrop-blur-md">
      <div className="bg-white dark:bg-[var(--color-kb-editor)] w-[520px] rounded-2xl shadow-2xl border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] flex flex-col overflow-hidden animate-in fade-in zoom-in-95 duration-200">
        <div className="flex items-center justify-between px-6 py-5 border-b border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] bg-[#fafafa] dark:bg-[var(--color-kb-panel)]/30 backdrop-blur-sm shadow-sm">
          <h3 className="font-display font-extrabold text-[15px] text-zinc-900 dark:text-[var(--color-kb-text-heading)] tracking-tight">{t('newKb')}</h3>
          <button onClick={onCancel} className="text-zinc-400 hover:text-red-500 hover:bg-red-50 dark:text-[var(--color-kb-text-muted)] dark:hover:text-red-400 dark:hover:bg-red-500/10 transition-all p-1.5 rounded-xl">
            <X size={18} strokeWidth={2.5} />
          </button>
        </div>
        
        <div className="px-6 pt-5 pb-2">
          <div className="flex p-1.5 bg-zinc-100/80 dark:bg-[var(--color-kb-panel-hover)] rounded-xl shadow-inner border border-zinc-200/50 dark:border-transparent">
            <button
              onClick={() => setCreationMode('blank')}
              className={`flex-1 flex justify-center items-center py-2 text-[13px] font-bold rounded-lg transition-all active:scale-[0.98] ${creationMode === 'blank' ? 'bg-white dark:bg-[var(--color-kb-editor)] text-indigo-600 dark:text-[var(--color-kb-accent)] shadow-md shadow-indigo-500/5' : 'text-zinc-500 dark:text-[var(--color-kb-text-muted)] hover:text-zinc-800 dark:hover:text-[var(--color-kb-text)] hover:bg-black/5 dark:hover:bg-white/5'}`}
            >
              <BookPlus size={16} strokeWidth={2.5} className="mr-2" />
              空白知识库
            </button>
            <button
              onClick={() => setCreationMode('git')}
              className={`flex-1 flex justify-center items-center py-2 text-[13px] font-bold rounded-lg transition-all active:scale-[0.98] ${creationMode === 'git' ? 'bg-white dark:bg-[var(--color-kb-editor)] text-indigo-600 dark:text-[var(--color-kb-accent)] shadow-md shadow-indigo-500/5' : 'text-zinc-500 dark:text-[var(--color-kb-text-muted)] hover:text-zinc-800 dark:hover:text-[var(--color-kb-text)] hover:bg-black/5 dark:hover:bg-white/5'}`}
            >
              <FolderGit2 size={16} strokeWidth={2.5} className="mr-2" />
              从 Git 导入
            </button>
          </div>
        </div>

        <div className="px-6 py-4 flex flex-col space-y-5">
          {creationMode === 'git' && (
            <div className="flex flex-col space-y-4">
              <div className="flex flex-col space-y-2">
                <label className="text-[13px] font-semibold text-[var(--color-kb-text-heading)] flex items-center">
                  <GitBranch size={16} className="mr-2" />
                  {t('gitRepoUrl')}
                </label>
                <input 
                  type="text" 
                  value={gitUrl}
                  onChange={e => setGitUrl(e.target.value)}
                  placeholder="https://github.com/owner/repo.git" 
                  className="w-full bg-[var(--color-kb-input-bg)] border border-[var(--color-kb-panel-border)] rounded-xl px-4 py-2.5 text-[14px] text-[var(--color-kb-text)] focus:outline-none focus:ring-2 focus:ring-[var(--color-kb-accent)]/20 focus:border-[var(--color-kb-accent)] transition-all shadow-sm"
                  autoFocus
                />
              </div>
              <div className="flex flex-col space-y-2">
                <label className="text-[13px] font-semibold text-[var(--color-kb-text-heading)]">{t('branch')}</label>
                <input 
                  type="text" 
                  value={gitBranch}
                  onChange={e => setGitBranch(e.target.value)}
                  placeholder="main" 
                  className="w-full bg-[var(--color-kb-input-bg)] border border-[var(--color-kb-panel-border)] rounded-xl px-4 py-2.5 text-[14px] text-[var(--color-kb-text)] focus:outline-none focus:ring-2 focus:ring-[var(--color-kb-accent)]/20 focus:border-[var(--color-kb-accent)] transition-all shadow-sm"
                />
              </div>
            </div>
          )}

          <div className="flex flex-col space-y-2">
            <label className="text-[13px] font-semibold text-[var(--color-kb-text-heading)]">{creationMode === 'git' ? '知识库名称' : t('kbName')}</label>
            <input 
              type="text" 
              value={newKbTitle}
              onChange={e => setNewKbTitle(e.target.value)}
              placeholder={t('kbNamePlaceholder')} 
              className="w-full bg-[var(--color-kb-input-bg)] border border-[var(--color-kb-panel-border)] rounded-xl px-4 py-2.5 text-[14px] text-[var(--color-kb-text)] focus:outline-none focus:ring-2 focus:ring-[var(--color-kb-accent)]/20 focus:border-[var(--color-kb-accent)] transition-all shadow-sm"
              autoFocus={creationMode === 'blank'}
            />
          </div>
          
          <div className="flex flex-col space-y-2">
            <label className="text-[13px] font-semibold text-[var(--color-kb-text-heading)]">{t('kbIconAvatar')}</label>
            <div className="flex items-start gap-4">
              <div className="w-[72px] h-[72px] rounded-xl border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel-hover)] flex items-center justify-center shadow-sm flex-shrink-0">
                <span className="text-[32px]">{newKbIcon || '📘'}</span>
              </div>
              
              <div className="flex-1 flex flex-col justify-center">
                <div className="flex flex-wrap gap-2 mb-2">
                   {predefinedIcons.map(icon => (
                       <button
                           key={icon}
                           type="button"
                           onClick={() => setNewKbIcon(icon)}
                           className={`w-9 h-9 flex items-center justify-center text-[18px] rounded-lg border transition-all ${newKbIcon === icon ? 'border-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/10 shadow-sm' : 'border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)] hover:bg-[var(--color-kb-panel-hover)]'}`}
                       >
                           {icon}
                       </button>
                   ))}
                </div>
              </div>
            </div>
          </div>

          <div className="flex flex-col space-y-2">
            <div className="flex items-center justify-between">
              <label className="text-[13px] font-semibold text-[var(--color-kb-text-heading)]">{t('kbCategory')}</label>
              <button
                type="button"
                onClick={() => {
                  setShowCategoryManager((value) => !value);
                  setCategoryError(null);
                }}
                className="text-[11px] font-semibold text-[var(--color-kb-accent)] hover:underline"
              >
                {showCategoryManager ? t('done') : t('manageCategories')}
              </button>
            </div>
            <div className="grid grid-cols-4 gap-1.5 max-h-[140px] overflow-y-auto pr-1">
              {categoryOptions.map((category) => (
                <button
                  key={category.code}
                  type="button"
                  onClick={() => setNewKbCategory(category.code)}
                  className={`px-2 py-1.5 rounded-lg border text-[12px] font-semibold transition-all shadow-sm ${newKbCategory === category.code ? 'border-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/5 text-[var(--color-kb-accent)]' : 'border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)] text-[var(--color-kb-text)] hover:bg-[var(--color-kb-panel-hover)]'}`}
                >
                  {categoryDisplayName(category)}
                </button>
              ))}
            </div>

            {showCategoryManager && (
              <div className="flex flex-col gap-2 rounded-xl border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)]/60 p-2">
                <div className="flex max-h-[150px] flex-col gap-1 overflow-y-auto pr-1">
                  {categoryOptions.map((category) => (
                    <div
                      key={`manage:${category.id}:${category.code}`}
                      className="flex items-center gap-1.5 rounded-lg border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)] px-2 py-1"
                    >
                      {editingCategoryId === category.id && category.id ? (
                        <>
                          <input
                            type="text"
                            value={editingCategoryName}
                            onChange={(event) => setEditingCategoryName(event.target.value)}
                            aria-label={t('categoryNamePlaceholder')}
                            className="min-w-0 flex-1 rounded-md border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-input-bg)] px-1.5 py-0.5 text-[12px] text-[var(--color-kb-text)]"
                          />
                          <input
                            type="number"
                            value={editingCategorySortOrder}
                            onChange={(event) => setEditingCategorySortOrder(event.target.value)}
                            aria-label={t('categorySortOrder')}
                            className="w-14 rounded-md border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-input-bg)] px-1.5 py-0.5 text-[12px] text-[var(--color-kb-text)]"
                          />
                          <button
                            type="button"
                            disabled={categoryBusy}
                            onClick={() => void handleUpdateCategory(category.id)}
                            aria-label={t('saveCategory')}
                            className="rounded-md p-1 text-emerald-600 hover:bg-emerald-500/10 disabled:opacity-50"
                          >
                            <Check size={13} />
                          </button>
                          <button
                            type="button"
                            disabled={categoryBusy}
                            onClick={() => setEditingCategoryId(null)}
                            aria-label={t('cancel', { ns: 'common' })}
                            className="rounded-md p-1 text-zinc-500 hover:bg-black/5 disabled:opacity-50"
                          >
                            <X size={13} />
                          </button>
                        </>
                      ) : (
                        <>
                          <span className="flex-1 truncate text-[12px] font-semibold text-[var(--color-kb-text)]">
                            {categoryDisplayName(category)}
                          </span>
                          <span className="text-[10px] text-[var(--color-kb-text-muted)]">{category.code}</span>
                          <button
                            type="button"
                            disabled={categoryBusy || !category.id}
                            onClick={() => handleStartEditCategory(category)}
                            aria-label={t('editCategory')}
                            className="rounded-md p-1 text-zinc-500 hover:bg-black/5 disabled:opacity-40"
                          >
                            <Pencil size={13} />
                          </button>
                          {!category.isSystem && (
                            <button
                              type="button"
                              disabled={categoryBusy || !category.id}
                              onClick={() => void handleDeleteCategory(category)}
                              aria-label={t('deleteCategory')}
                              className="rounded-md p-1 text-red-500 hover:bg-red-500/10 disabled:opacity-40"
                            >
                              <Trash2 size={13} />
                            </button>
                          )}
                        </>
                      )}
                    </div>
                  ))}
                </div>
                <div className="flex items-center gap-1.5">
                  <input
                    type="text"
                    value={newCategoryCode}
                    onChange={(event) => setNewCategoryCode(event.target.value)}
                    placeholder={t('categoryCodePlaceholder')}
                    aria-label={t('categoryCodePlaceholder')}
                    className="w-24 rounded-md border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-input-bg)] px-2 py-1 text-[12px] text-[var(--color-kb-text)]"
                  />
                  <input
                    type="text"
                    value={newCategoryName}
                    onChange={(event) => setNewCategoryName(event.target.value)}
                    placeholder={t('categoryNamePlaceholder')}
                    aria-label={t('categoryNamePlaceholder')}
                    className="min-w-0 flex-1 rounded-md border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-input-bg)] px-2 py-1 text-[12px] text-[var(--color-kb-text)]"
                  />
                  <button
                    type="button"
                    disabled={categoryBusy || isBlank(newCategoryCode) || isBlank(newCategoryName)}
                    onClick={() => void handleCreateCategory()}
                    aria-label={t('addCategory')}
                    className="flex items-center gap-1 rounded-md bg-[var(--color-kb-accent)] px-2 py-1 text-[12px] font-semibold text-white hover:bg-[var(--color-kb-accent-hover)] disabled:opacity-50"
                  >
                    {categoryBusy ? <Loader2 size={13} className="animate-spin" /> : <Plus size={13} />}
                    {t('addCategory')}
                  </button>
                </div>
                {categoryError && (
                  <p role="alert" className="text-[11px] text-red-500">{categoryError}</p>
                )}
              </div>
            )}
          </div>

          <div className="flex flex-col space-y-2">
            <label className="text-[13px] font-semibold text-[var(--color-kb-text-heading)]">{t('kbType')}</label>
            <div className="grid grid-cols-3 gap-2.5">
              <button
                type="button"
                onClick={() => setNewKbType('personal')}
                className={`flex flex-col items-start px-3 py-2.5 rounded-xl border transition-all shadow-sm ${newKbType === 'personal' ? 'border-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/5 text-[var(--color-kb-accent)]' : 'border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)] text-[var(--color-kb-text)] hover:bg-[var(--color-kb-panel-hover)] hover:border-[var(--color-kb-text-muted)]/30'}`}
              >
                <span className="font-semibold text-[13px] mb-0.5 tracking-wide">{t('personalKb')}</span>
                <span className={`text-[11px] leading-tight ${newKbType === 'personal' ? 'text-[var(--color-kb-accent)]/80' : 'text-[var(--color-kb-text-muted)]'}`}>{t('personalKbDesc')}</span>
              </button>
              <button
                type="button"
                onClick={() => setNewKbType('team')}
                className={`flex flex-col items-start px-3 py-2.5 rounded-xl border transition-all shadow-sm ${newKbType === 'team' ? 'border-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/5 text-[var(--color-kb-accent)]' : 'border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)] text-[var(--color-kb-text)] hover:bg-[var(--color-kb-panel-hover)] hover:border-[var(--color-kb-text-muted)]/30'}`}
              >
                <span className="font-semibold text-[13px] mb-0.5 tracking-wide">{t('teamKb')}</span>
                <span className={`text-[11px] leading-tight ${newKbType === 'team' ? 'text-[var(--color-kb-accent)]/80' : 'text-[var(--color-kb-text-muted)]'}`}>{t('teamKbDesc')}</span>
              </button>
              <button 
                type="button"
                onClick={() => setNewKbType('public')}
                className={`flex flex-col items-start px-3 py-2.5 rounded-xl border transition-all shadow-sm ${newKbType === 'public' ? 'border-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/5 text-[var(--color-kb-accent)]' : 'border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)] text-[var(--color-kb-text)] hover:bg-[var(--color-kb-panel-hover)] hover:border-[var(--color-kb-text-muted)]/30'}`}
              >
                <span className="font-semibold text-[13px] mb-0.5 tracking-wide">{t('sharedKb')}</span>
                <span className={`text-[11px] leading-tight ${newKbType === 'public' ? 'text-[var(--color-kb-accent)]/80' : 'text-[var(--color-kb-text-muted)]'}`}>{t('sharedKbDesc')}</span>
              </button>
            </div>
          </div>
        </div>
        <div className="flex items-center justify-end px-6 py-4 border-t border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)]/50 space-x-3">
          <button 
            onClick={onCancel}
            className="px-5 py-2.5 text-[14px] font-medium text-[var(--color-kb-text-heading)] hover:bg-[var(--color-kb-panel-border)] rounded-xl transition-all"
          >
            {t('cancel', { ns: 'common' })}
          </button>
          <button 
            onClick={handleCreate}
            disabled={isBlank(newKbTitle) || (creationMode === 'git' && isBlank(gitUrl)) || isImporting}
            className="px-6 py-2.5 text-[14px] font-semibold bg-[var(--color-kb-accent)] text-white rounded-xl hover:bg-[var(--color-kb-accent-hover)] transition-all disabled:opacity-50 disabled:cursor-not-allowed shadow-[0_4px_12px_rgba(37,99,235,0.2)] dark:shadow-[0_4px_12px_rgba(59,130,246,0.2)] flex items-center hover:shadow-[0_6px_16px_rgba(37,99,235,0.3)] tracking-wide"
          >
            {isImporting ? (
              <><Loader2 size={15} className="mr-1.5 animate-spin" /> {t('importing')}</>
            ) : creationMode === 'git' ? (
              <><FolderGit2 size={15} className="mr-1.5" /> {t('importAndCreate')}</>
            ) : (
              <><Plus size={15} className="mr-1.5" /> {t('create', { ns: 'common' })}</>
            )}
          </button>
        </div>
      </div>
    </div>
  );
}
