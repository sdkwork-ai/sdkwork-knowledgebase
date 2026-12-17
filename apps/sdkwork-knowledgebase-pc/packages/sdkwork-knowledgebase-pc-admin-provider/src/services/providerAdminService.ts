import {
  getKnowledgebaseBackendSdkClient,
} from 'sdkwork-knowledgebase-pc-admin-core';
import {
  ProviderAdminService as SharedProviderAdminService,
} from 'sdkwork-knowledgebase-pc-admin-provider-ui';

export { providerBindingActions } from 'sdkwork-knowledgebase-pc-admin-provider-ui';
export type {
  ProviderAdminCursorPage,
  ProviderAdminServicePort,
  ProviderAdminSpace,
} from 'sdkwork-knowledgebase-pc-admin-provider-ui';

/**
 * Knowledgebase-hosted service binding. The transport implementation lives in
 * the host-agnostic UI package; this subclass only supplies the Knowledgebase
 * application's composed backend SDK client by default.
 */
export class ProviderAdminService extends SharedProviderAdminService {
  constructor(
    resolveClient: ConstructorParameters<typeof SharedProviderAdminService>[0] = () => (
      getKnowledgebaseBackendSdkClient().client
    ),
  ) {
    super(resolveClient);
  }
}

export const providerAdminService = new ProviderAdminService();
