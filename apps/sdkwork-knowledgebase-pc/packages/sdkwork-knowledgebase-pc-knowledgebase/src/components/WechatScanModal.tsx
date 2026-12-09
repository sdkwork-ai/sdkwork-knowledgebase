import { useEffect, useRef, useState } from 'react';
import QRCode from 'qrcode';
import { CheckCircle2, CircleAlert, Loader2, QrCode, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import {
  isKnowledgebaseApiAvailable,
  useKnowledgebaseRuntimeConfig,
} from 'sdkwork-knowledgebase-pc-core';
import { resolvePrimaryKnowledgebaseKbId } from '../services/knowledgeFileUploadService';

import {
  createKnowledgeScanUploadSession,
  disposeKnowledgeScanUploadSession,
  waitForKnowledgeScanUpload,
  type KnowledgeScanUploadPurpose,
  type KnowledgeScanUploadResult,
  type KnowledgeScanUploadSession,
} from '../services/knowledgeScanUploadService';

export interface WechatScanModalProps {
  isOpen: boolean;
  purpose: KnowledgeScanUploadPurpose;
  onClose: () => void;
  /**
   * Receives the uploaded image. Returning a promise keeps the session folder
   * alive until the caller has finished with it (an editor image is moved out
   * of the temporary folder before the folder is deleted). Returning
   * `{ keepSession: true }` asks the dialog to keep the folder because the
   * caller still references the file inside it.
   */
  onUploaded: (
    result: KnowledgeScanUploadResult,
  ) => void | { keepSession?: boolean } | Promise<void | { keepSession?: boolean }>;
}

type ScanPhase =
  | { kind: 'creating' }
  | { kind: 'waiting'; session: KnowledgeScanUploadSession; qrDataUrl: string }
  | { kind: 'fetching' }
  | { kind: 'error'; message: string };

/**
 * Runtime configuration fallback used when the dialog is rendered outside the
 * knowledgebase runtime provider (for example while a parent page is mounted
 * with the dialog closed). Without a provider the dialog reports the
 * unavailable state instead of failing the whole page render.
 */
interface ScanUploadRuntimeConfig {
  entryUrlTemplate: string;
  ttlSeconds: number;
  pollIntervalMs: number;
  maxImageBytes: number;
}

const SCAN_UPLOAD_FALLBACK_CONFIG: ScanUploadRuntimeConfig = {
  entryUrlTemplate: '',
  ttlSeconds: 600,
  pollIntervalMs: 1500,
  maxImageBytes: 20 * 1024 * 1024,
};

function useScanUploadRuntimeConfig(): ScanUploadRuntimeConfig {
  try {
    return useKnowledgebaseRuntimeConfig().scanUpload;
  } catch {
    return SCAN_UPLOAD_FALLBACK_CONFIG;
  }
}

/**
 * Scan-to-upload dialog for the WeChat article surfaces.
 *
 * Opening it creates a per-session Drive folder plus a short-lived `writer`
 * share link, renders that link as a QR code, and polls the folder until the
 * phone uploads the image. The uploaded image is handed to the caller as a
 * data URL (the cover cropper's input) and the session is retired.
 */
export function WechatScanModal({ isOpen, purpose, onClose, onUploaded }: WechatScanModalProps) {
  const { t } = useTranslation('editor');
  const runtimeConfig = useScanUploadRuntimeConfig();
  const [phase, setPhase] = useState<ScanPhase>({ kind: 'creating' });
  const [remainingSeconds, setRemainingSeconds] = useState(0);
  const sessionRef = useRef<KnowledgeScanUploadSession | null>(null);
  const abortRef = useRef<AbortController | null>(null);
  const keepSessionRef = useRef(false);
  // The caller passes an inline handler; keep the latest one without letting a
  // re-render restart the session.
  const onUploadedRef = useRef(onUploaded);
  onUploadedRef.current = onUploaded;

  // Decide the unavailable state during render so the dialog never shows a
  // spinner for a deployment or session that cannot upload at all.
  // The Drive deployment publishes its own landing URL; the runtime
  // configuration is only a fallback. Render-time we can only decide whether a
  // session can be attempted at all (signed in with a knowledge base).
  const kbId = isKnowledgebaseApiAvailable() ? resolvePrimaryKnowledgebaseKbId() : null;
  const scanUploadConfigured = kbId !== null;
  const effectivePhase: ScanPhase = scanUploadConfigured
    ? phase
    : {
      kind: 'error',
      message: t('wechatScanUnavailableDescription', {
        defaultValue: '未配置扫码上传服务，或当前未登录知识库。',
      }),
    };

  useEffect(() => {
    if (!isOpen) {
      return undefined;
    }
    const config = runtimeConfig;
    if (!scanUploadConfigured || kbId === null) {
      return undefined;
    }

    const controller = new AbortController();
    abortRef.current = controller;
    let disposed = false;
    keepSessionRef.current = false;
    setPhase({ kind: 'creating' });

    void (async () => {
      try {
        const session = await createKnowledgeScanUploadSession({
          kbId,
          purpose,
          entryUrlTemplate: config.entryUrlTemplate,
          ttlSeconds: config.ttlSeconds,
        });
        sessionRef.current = session;
        if (disposed) {
          void disposeKnowledgeScanUploadSession(session);
          return;
        }
        const qrDataUrl = await QRCode.toDataURL(session.entryUrl, { width: 240, margin: 1 });
        setPhase({ kind: 'waiting', session, qrDataUrl });
        setRemainingSeconds(Math.max(0, Math.round((session.expiresAtEpochMs - Date.now()) / 1000)));

        const result = await waitForKnowledgeScanUpload(session, {
          signal: controller.signal,
          intervalMs: config.pollIntervalMs,
        });
        if (disposed || controller.signal.aborted) {
          return;
        }
        if (result === null) {
          setPhase({
            kind: 'error',
            message: t('wechatScanExpired', { defaultValue: '二维码已过期，请重新发起扫码上传。' }),
          });
          return;
        }
        setPhase({ kind: 'fetching' });
        const outcome = await onUploadedRef.current(result);
        keepSessionRef.current = outcome !== undefined
          && outcome !== null
          && typeof outcome === 'object'
          && outcome.keepSession === true;
      } catch (error) {
        if (!disposed && !controller.signal.aborted) {
          setPhase({
            kind: 'error',
            message: error instanceof Error && error.message !== ''
              ? error.message
              : t('wechatScanFailed', { defaultValue: '扫码上传失败，请稍后重试。' }),
          });
        }
      } finally {
        const session = sessionRef.current;
        sessionRef.current = null;
        if (session !== null && !keepSessionRef.current) {
          void disposeKnowledgeScanUploadSession(session);
        }
      }
    })();

    return () => {
      disposed = true;
      controller.abort();
      abortRef.current = null;
    };
  }, [isOpen, purpose, runtimeConfig, t, scanUploadConfigured, kbId]);

  useEffect(() => {
    if (!isOpen || phase.kind !== 'waiting') {
      return undefined;
    }
    const timer = window.setInterval(() => {
      setRemainingSeconds(Math.max(0, Math.round((phase.session.expiresAtEpochMs - Date.now()) / 1000)));
    }, 1000);
    return () => window.clearInterval(timer);
  }, [isOpen, phase]);

  if (!isOpen) {
    return null;
  }

  const close = () => {
    abortRef.current?.abort();
    abortRef.current = null;
    const session = sessionRef.current;
    sessionRef.current = null;
    if (session !== null && !keepSessionRef.current) {
      void disposeKnowledgeScanUploadSession(session);
    }
    onClose();
  };

  return (
    <div className="fixed inset-0 bg-zinc-950/40 backdrop-blur-md z-[300] flex items-center justify-center p-4 animate-in fade-in duration-200">
      <div className="bg-[var(--color-kb-panel)] border border-[var(--color-kb-panel-border)] rounded-2xl max-w-sm w-full overflow-hidden shadow-2xl flex flex-col">
        <div className="p-5 border-b border-[var(--color-kb-panel-border)] flex items-center justify-between">
          <span className="text-base font-bold text-[var(--color-kb-text-heading)]">
            {t('scanUploadTitle', { ns: 'editor' })}
          </span>
          <button
            type="button"
            onClick={close}
            aria-label={t('close', { ns: 'common', defaultValue: 'Close' })}
            className="text-[var(--color-kb-text-muted)] hover:text-[var(--color-kb-text)] transition-colors"
          >
            <X size={18} />
          </button>
        </div>

        <div className="p-6 flex flex-col items-center text-center gap-4">
          {effectivePhase.kind === 'creating' || effectivePhase.kind === 'fetching' ? (
            <>
              <Loader2 size={28} className="animate-spin text-[var(--color-kb-accent)]" />
              <p className="text-sm font-bold text-[var(--color-kb-text-heading)]">
                {effectivePhase.kind === 'creating'
                  ? t('wechatScanCreating', { defaultValue: '正在生成二维码…' })
                  : t('wechatScanFetching', { defaultValue: '手机已上传，正在取回图片…' })}
              </p>
            </>
          ) : null}

          {effectivePhase.kind === 'waiting' ? (
            <>
              <div className="bg-white p-2 rounded-xl border border-[var(--color-kb-panel-border)]">
                <img src={effectivePhase.qrDataUrl} alt="QR" width={240} height={240} />
              </div>
              <p className="text-sm font-bold text-[var(--color-kb-text-heading)] flex items-center gap-1.5">
                <QrCode size={15} /> {t('wechatScanWaiting', { defaultValue: '请用手机微信扫码上传' })}
              </p>
              <p className="text-xs text-[var(--color-kb-text-muted)] leading-5">
                {t('wechatScanWaitingHint', {
                  defaultValue: '扫码后在手机上选择图片，上传完成后这里会自动继续。',
                })}
              </p>
              <p className="text-xs text-[var(--color-kb-text-muted)]">
                {t('wechatScanExpiresIn', {
                  defaultValue: '二维码剩余有效时间 {{seconds}} 秒',
                  seconds: remainingSeconds,
                })}
              </p>
            </>
          ) : null}

          {effectivePhase.kind === 'error' ? (
            <>
              <div className="w-12 h-12 rounded-full bg-amber-500/10 text-amber-500 flex items-center justify-center border border-amber-500/20">
                <CircleAlert size={24} />
              </div>
              <p className="text-sm font-bold text-[var(--color-kb-text-heading)]">
                {t('wechatScanFailedTitle', { defaultValue: '扫码上传未完成' })}
              </p>
              <p className="text-xs text-[var(--color-kb-text-muted)] leading-5 max-w-[280px]">
                {effectivePhase.message}
              </p>
            </>
          ) : null}
        </div>

        {effectivePhase.kind === 'error' ? (
          <div className="px-6 pb-5 flex justify-center">
            <button
              type="button"
              onClick={close}
              className="px-5 py-2.5 text-[13px] font-bold text-[var(--color-kb-text)] border border-[var(--color-kb-panel-border)] bg-[var(--color-kb-editor)] hover:bg-[var(--color-kb-panel)] rounded-xl transition-all active:scale-95 shadow-sm inline-flex items-center gap-2"
            >
              <CheckCircle2 size={14} /> {t('close', { ns: 'common', defaultValue: 'Close' })}
            </button>
          </div>
        ) : null}
      </div>
    </div>
  );
}
