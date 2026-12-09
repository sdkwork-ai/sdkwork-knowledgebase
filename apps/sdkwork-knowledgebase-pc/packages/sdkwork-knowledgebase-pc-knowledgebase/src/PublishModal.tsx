import { useState } from 'react';
import { X, Send, Check, AlertCircle } from 'lucide-react';
import { isKnowledgebaseApiAvailable } from 'sdkwork-knowledgebase-pc-core';
import { DocumentMeta } from './services/document';
export interface PublishModalProps {
  documents: DocumentMeta[];
  onClose: () => void;
  onWechatFlow?: () => void;
}

type PublishPlatformAvailability = 'available' | 'platform-tool' | 'unavailable';

interface PublishPlatform {
  id: string;
  name: string;
  icon: string;
  desc: string;
  availability: PublishPlatformAvailability;
}

// Capability matrix aligned with the platform content-publish service:
// WeChat is the only channel the Knowledgebase app-api owns end to end.
// Facebook / X / Douyin belong to the platform content-publish tool and are
// not callable from this page yet; Toutiao and Xiaohongshu expose no public
// creator-publishing API. Do not list CMS/blog integrations that no provider
// implements — the previous "coming soon" grid advertised capabilities that
// did not exist.
const PUBLISH_PLATFORMS: PublishPlatform[] = [
  {
    id: 'wechat',
    name: '微信公众号',
    icon: '💬',
    desc: '已接入：多图文、预览与发布',
    availability: 'available',
  },
  {
    id: 'facebook',
    name: 'Facebook',
    icon: 'f',
    desc: '由平台内容发布工具提供，知识库暂未接入',
    availability: 'platform-tool',
  },
  {
    id: 'twitter',
    name: 'X / Twitter',
    icon: 'X',
    desc: '由平台内容发布工具提供，知识库暂未接入',
    availability: 'platform-tool',
  },
  {
    id: 'douyin',
    name: '抖音',
    icon: '🎵',
    desc: '由平台内容发布工具提供，知识库暂未接入',
    availability: 'platform-tool',
  },
  {
    id: 'toutiao',
    name: '头条号',
    icon: 'T',
    desc: '平台无公开的创作者发布 API，暂不支持',
    availability: 'unavailable',
  },
  {
    id: 'xiaohongshu',
    name: '小红书',
    icon: 'R',
    desc: '平台无公开的创作者发布 API，暂不支持',
    availability: 'unavailable',
  },
];

const AVAILABILITY_LABEL: Record<PublishPlatformAvailability, string> = {
  available: '已接入',
  'platform-tool': '平台工具提供',
  unavailable: '暂不支持',
};

export function PublishModal({ documents, onClose, onWechatFlow }: PublishModalProps) {
  const [selectedPlatform, setSelectedPlatform] = useState<string>('wechat');
  const apiMode = isKnowledgebaseApiAvailable();

  const togglePlatform = (id: string) => {
    setSelectedPlatform(id);
  };

  const handlePublish = () => {
    // WeChat is the only platform with an in-app publish flow. Other entries
    // are capability labels, not silent no-ops: the button is disabled for
    // every non-available platform.
    if (selectedPlatform === 'wechat') {
      onWechatFlow?.();
    }
  };

  return (
    <div className="fixed inset-0 bg-zinc-950/40 z-[100] flex items-center justify-center backdrop-blur-md">
      <div className="bg-white dark:bg-[var(--color-kb-editor)] w-[880px] h-[640px] rounded-2xl shadow-2xl border border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] flex flex-col overflow-hidden animate-in fade-in zoom-in duration-200">
        <div className="flex items-center justify-between px-6 py-5 border-b border-zinc-200/80 dark:border-[var(--color-kb-panel-border)] bg-[#fafafa] dark:bg-[var(--color-kb-panel)]/30 shadow-sm z-10">
          <div>
            <h3 className="font-display font-extrabold text-[16px] tracking-tight text-zinc-900 dark:text-[var(--color-kb-text-heading)]">多渠道发布</h3>
            <p className="text-[12px] font-medium text-zinc-500 dark:text-[var(--color-kb-text-muted)] mt-1">将 {documents.length} 篇文章分发至多平台</p>
          </div>
          <button onClick={onClose} className="text-zinc-400 hover:text-red-500 hover:bg-red-50 dark:text-[var(--color-kb-text-muted)] transition-all p-2 rounded-xl active:scale-95">
            <X size={18} strokeWidth={2.5} />
          </button>
        </div>
        
        <div className="flex flex-1 overflow-hidden">
          {/* Left panel: selected docs */}
          <div className="w-[32%] border-r border-[var(--color-kb-panel-border)]/80 bg-[var(--color-kb-panel)]/30 flex flex-col">
            <div className="px-5 py-4 border-b border-[var(--color-kb-panel-border)]/50 text-[13px] font-bold text-[var(--color-kb-text-heading)] uppercase tracking-wider">
              待发布内容 ({documents.length})
            </div>
            <div className="flex-1 overflow-y-auto p-4 space-y-2">
              {documents.map(doc => (
                <div key={doc.id} className="text-[13px] font-medium px-4 py-3 rounded-xl bg-[var(--color-kb-editor)] border border-[var(--color-kb-panel-border)] text-[var(--color-kb-text)] line-clamp-2 shadow-sm relative overflow-hidden" title={doc.title}>
                  <div className="absolute left-0 top-0 bottom-0 w-1 bg-[var(--color-kb-accent)]"></div>
                  {doc.title}
                </div>
              ))}
            </div>
          </div>
          
          {/* Right panel: platforms */}
          <div className="flex-1 flex flex-col min-w-0 bg-[var(--color-kb-editor)]">
            <div className="px-6 py-4 border-b border-[var(--color-kb-panel-border)]/50 text-[13px] font-bold text-[var(--color-kb-text-heading)] uppercase tracking-wider flex items-center justify-between">
              <span>选择发布平台</span>
              <span className="text-[11px] font-medium text-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/10 px-2.5 py-1 rounded-md">当前仅公众号可直接发布</span>
            </div>
            {apiMode && (
              <div className="mx-5 mt-4 flex shrink-0 items-start gap-2 rounded-xl border border-emerald-200/80 bg-emerald-50 px-4 py-3 text-[12px] text-emerald-900 dark:border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-100">
                <AlertCircle size={16} className="shrink-0 mt-0.5" />
                <span>微信公众号已接入 Knowledgebase SDK；Facebook / X / 抖音请使用平台内容发布工具；头条号与小红书暂无公开创作者发布 API。</span>
              </div>
            )}
            <div className="flex-1 overflow-y-auto p-5 grid grid-cols-2 gap-4 auto-rows-max">
              {PUBLISH_PLATFORMS.map(platform => {
                const isSelected = selectedPlatform === platform.id;
                const isDisabled = platform.availability !== 'available';
                return (
                  <div
                    key={platform.id}
                    onClick={() => {
                      if (isDisabled) return;
                      togglePlatform(platform.id);
                    }}
                    className={`flex items-center p-3.5 rounded-2xl border-2 transition-all ${
                      isDisabled
                        ? 'opacity-40 cursor-not-allowed bg-[var(--color-kb-panel)]/50 border-transparent grayscale select-none' 
                        : 'cursor-pointer active:scale-[0.98]'
                    } ${
                      isSelected && !isDisabled
                        ? 'border-[var(--color-kb-accent)] bg-[var(--color-kb-accent)]/5 shadow-md' 
                        : !isDisabled
                          ? 'border-transparent hover:border-[var(--color-kb-panel-border)]/80 hover:bg-[var(--color-kb-panel-hover)] bg-[var(--color-kb-panel)]/20' 
                          : ''
                    }`}
                  >
                    <div className="w-10 h-10 rounded-xl bg-white dark:bg-white/5 border border-zinc-200/50 dark:border-white/10 flex items-center justify-center text-xl shadow-sm mr-4 shrink-0 relative overflow-hidden">
                      {platform.icon}
                    </div>
                    <div className="flex-1 min-w-0">
                      <div className={`text-[13.5px] font-bold truncate ${isSelected ? 'text-[var(--color-kb-accent)]' : 'text-[var(--color-kb-text-heading)]'}`}>
                        {platform.name}
                      </div>
                      <div className={`text-[11px] font-medium truncate mt-0.5 ${isDisabled ? 'text-zinc-400' : isSelected ? 'text-[var(--color-kb-accent)]/80' : 'text-[var(--color-kb-text-muted)]'}`}>
                        {AVAILABILITY_LABEL[platform.availability]} · {platform.desc}
                      </div>
                    </div>
                    <div className="ml-3 flex-shrink-0">
                      {isSelected && !isDisabled ? (
                        <div className="w-5 h-5 bg-[var(--color-kb-accent)] text-white rounded-full flex items-center justify-center shadow-sm"><Check size={12} strokeWidth={3} /></div>
                      ) : (
                        <div className={`w-5 h-5 border-2 border-[var(--color-kb-panel-border)] rounded-full bg-[var(--color-kb-editor)] shadow-sm ${isDisabled ? 'opacity-50' : ''}`} />
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
        
        <div className="px-6 py-4 border-t border-[var(--color-kb-panel-border)] bg-[var(--color-kb-panel)]/50 flex items-center justify-between z-10 shadow-[0_-4px_20px_rgba(0,0,0,0.02)]">
          <div className="text-[12.5px] font-bold text-[var(--color-kb-text-muted)] bg-[var(--color-kb-editor)] px-3 py-1.5 rounded-lg border border-[var(--color-kb-panel-border)]/80 shadow-sm">
            已选中 <span className="text-[var(--color-kb-text-heading)] mx-1">{selectedPlatform && PUBLISH_PLATFORMS.find(p => p.id === selectedPlatform)?.availability === 'available' ? 1 : 0}</span> 个可发布渠道
          </div>
          <div className="flex space-x-3">
            <button
              onClick={onClose}
              className="px-5 py-2.5 text-[13px] font-bold text-[var(--color-kb-text)] border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-editor)] hover:bg-[var(--color-kb-panel)] rounded-xl transition-all disabled:opacity-50 active:scale-95 shadow-sm"
            >
              放弃
            </button>
            <button
              onClick={handlePublish}
              disabled={!selectedPlatform || PUBLISH_PLATFORMS.find(p => p.id === selectedPlatform)?.availability !== 'available'}
              className="px-6 py-2.5 text-[13px] font-extrabold bg-[var(--color-kb-accent)] hover:bg-[var(--color-kb-accent-hover)] text-white rounded-xl transition-all disabled:opacity-40 disabled:grayscale disabled:cursor-not-allowed shadow-md hover:shadow-lg active:scale-95 flex items-center space-x-2"
            >
              <Send size={15} strokeWidth={2.5} />
              <span>{selectedPlatform === 'wechat' ? '进入公众号发布' : `一键聚合发布 (${documents.length} 篇)`}</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
