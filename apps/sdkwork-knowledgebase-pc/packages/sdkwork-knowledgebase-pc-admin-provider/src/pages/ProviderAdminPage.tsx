import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import {
  canAccessKnowledgebaseAdminConsole,
  isKnowledgebaseBackendApiAvailable,
} from 'sdkwork-knowledgebase-pc-admin-core';
import {
  resolveUserFacingErrorMessage,
  useKnowledgebaseRuntime,
  useKnowledgebaseSessionSnapshot,
} from 'sdkwork-knowledgebase-pc-core';
import { ProviderAdminWorkspace } from './ProviderAdminWorkspace';
import { providerAdminService } from '../services/providerAdminService';

/**
 * Knowledgebase-owned Provider administration page.
 *
 * The actual workspace is host-agnostic and is shared with the CloudRouter
 * storage center; this wrapper supplies the Knowledgebase application's
 * runtime session, permission check, router, and safe error mapper.
 */
export function ProviderAdminPage() {
  const navigate = useNavigate();
  const translation = useTranslation();
  const runtime = useKnowledgebaseRuntime();
  const session = useKnowledgebaseSessionSnapshot(runtime.session);
  return (
    <ProviderAdminWorkspace
      apiAvailable={isKnowledgebaseBackendApiAvailable()}
      canAccess={canAccessKnowledgebaseAdminConsole(session.context?.permissionScope)}
      onBack={() => navigate('/admin')}
      resolveErrorMessage={(error) => resolveUserFacingErrorMessage(error, (key, options) => translation.t(key, options))}
      service={providerAdminService}
    />
  );
}
