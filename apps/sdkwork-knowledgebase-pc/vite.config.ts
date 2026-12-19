import { resolveViteEnvironment, resolveLucideReactEntry, resolveViteRuntimeProfile } from '../../../sdkwork-specs/tools/vite-runtime-profile.mjs';
import { resolveBrowserDistOutDir } from '../../../sdkwork-specs/tools/browser-dist-layout.mjs';
import { readFileSync } from 'node:fs';

import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import path from 'path';
import { fileURLToPath } from 'node:url';
import {defineConfig, loadEnv} from 'vite';
import { createSdkworkCredentialEntryBootstrapVitePlugin } from '@sdkwork/iam-credential-entry/vite';
import { browserSecurityHeadersPlugin } from './config/browser/securityHeaders';
import { toKnowledgebaseViteBasePath } from './packages/sdkwork-knowledgebase-pc-core/src/config/browserBasePath';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

const repoRoot = path.resolve(__dirname, '../..');
const appbaseRoot = path.resolve(repoRoot, '../sdkwork-appbase');
const iamRoot = path.resolve(repoRoot, '../sdkwork-iam');
const DEFAULT_PLATFORM_API_GATEWAY_TARGET = 'http://127.0.0.1:3900';

const APP_SOURCE_CHUNKS = [
  ['packages/sdkwork-knowledgebase-pc-knowledgebase/src/', 'feature-knowledgebase'],
  ['packages/sdkwork-knowledgebase-pc-knowledge/src/', 'feature-knowledge'],
  ['packages/sdkwork-knowledgebase-pc-search/src/', 'feature-search'],
  ['packages/sdkwork-knowledgebase-pc-shell/src/', 'feature-shell'],
  ['packages/sdkwork-knowledgebase-pc-admin-provider/src/', 'feature-admin-provider'],
  ['packages/sdkwork-knowledgebase-pc-core/src/', 'feature-core'],
  ['packages/sdkwork-knowledgebase-pc-commons/src/', 'feature-commons'],
] as const;

const APP_SOURCE_SUB_CHUNKS = [
  [
    [
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/WechatPublishPage',
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/components/WechatPublishModal',
    ],
    'feature-wechat-publish',
  ],
  [
    [
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/services/wechat',
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/services/wechatCredentialStore',
    ],
    'feature-wechat-services',
  ],
  [
    [
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/components/players/',
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/MediaViewer.tsx',
      'packages/sdkwork-knowledgebase-pc-knowledgebase/src/PdfViewer.tsx',
    ],
    'feature-media-viewers',
  ],
] as const;

const VENDOR_CHUNKS = [
  [
    'vendor-react',
    [
      '/node_modules/react/',
      '/node_modules/react-dom/',
      '/node_modules/react-router',
      '/node_modules/scheduler/',
    ],
  ],
  ['vendor-monaco', ['@monaco-editor', 'monaco-editor']],
  ['vendor-editor', ['@tiptap', 'prosemirror', '@codemirror', '/codemirror/', 'orderedmap', 'w3c-keyname']],
  ['vendor-pdf', ['pdfjs', 'react-pdf']],
  ['vendor-canvas', ['html2canvas', 'canvg', 'rgbcolor']],
  ['vendor-pdf-export', ['jspdf']],
  [
    'vendor-markdown',
    ['@uiw/react-md-editor', 'marked', 'highlight.js', 'rehype', 'remark', 'mdast', 'hast', 'unist', 'dompurify'],
  ],
  ['vendor-ui', ['@radix-ui', '@dnd-kit', 'lucide-react', '/motion/', 'framer-motion']],
  ['vendor-i18n', ['i18next', 'react-i18next']],
  ['vendor-virtualization', ['@tanstack/react-virtual']],
] as const;

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

const MAX_JAVASCRIPT_CHUNK_BYTES = 650 * 1024;

function bundleSizeBudgetPlugin() {
  return {
    name: 'sdkwork-knowledgebase-bundle-size-budget',
    apply: 'build' as const,
    generateBundle(_options: unknown, bundle: Record<string, { type: string; code?: string }>) {
      const oversized = Object.entries(bundle)
        .filter(([, output]) => output.type === 'chunk')
        .map(([fileName, output]) => ({ fileName, bytes: Buffer.byteLength(output.code || '', 'utf8') }))
        .filter(({ bytes }) => bytes > MAX_JAVASCRIPT_CHUNK_BYTES);
      if (oversized.length > 0) {
        const details = oversized
          .map(({ fileName, bytes }) => `${fileName}: ${bytes} bytes`)
          .join(', ');
        throw new Error(
          `JavaScript chunk budget exceeded (${MAX_JAVASCRIPT_CHUNK_BYTES} bytes): ${details}`,
        );
      }
    },
  };
}

// Vite 8 runs Rolldown, whose native code-splitting primitive is
// `output.advancedChunks`. The legacy `manualChunks` callback is not applied to
// dynamic-import graphs, which collapsed the knowledge feature into one oversized
// chunk. Groups are ordered by priority (highest first).
const CHUNK_MAX_SIZE_BYTES = 640 * 1024;

function includesAny(fragments: readonly string[]) {
  return (id: string) => fragments.some((fragment) => id.includes(fragment));
}

const CHUNK_GROUPS = [
  ...APP_SOURCE_SUB_CHUNKS.map(([fragments, name]) => ({
    name,
    test: includesAny(fragments),
    priority: 40,
    maxSize: CHUNK_MAX_SIZE_BYTES,
  })),
  ...APP_SOURCE_CHUNKS.map(([fragment, name]) => ({
    name,
    test: includesAny([fragment]),
    priority: 30,
    maxSize: CHUNK_MAX_SIZE_BYTES,
  })),
  ...VENDOR_CHUNKS.map(([name, fragments]) => ({
    name,
    test: includesAny(fragments),
    // Vendor groups must win over the app-source groups: a third-party
    // module imported by a feature source otherwise lands in the feature
    // chunk and gets split by `maxSize`, which can create circular imports
    // between sibling feature chunks (module-init order then reads an
    // undefined import, e.g. OrderedMap.empty during prosemirror-history init).
    priority: 50,
    // The editor stack (ProseMirror/Tiptap) is one tightly-coupled module
    // graph; splitting it by size makes sibling chunks import each other in
    // a cycle, so `OrderedMap.empty` is read before it is initialized
    // (`Cannot read properties of undefined (reading 'empty')`). Keep the
    // group whole; the single chunk stays under the size budget.
    ...(name === 'vendor-editor' ? {} : { maxSize: CHUNK_MAX_SIZE_BYTES }),
  })),
  {
    name: 'vendor',
    test: (id: string) => id.includes('/node_modules/'),
    priority: 25,
    maxSize: CHUNK_MAX_SIZE_BYTES,
  },
];

export default defineConfig(({mode}) => {
  const env = loadEnv(mode, __dirname, '');
  const bootstrapAccessToken = env.SDKWORK_ACCESS_TOKEN ?? process.env.SDKWORK_ACCESS_TOKEN;
  const browserBasePath = toKnowledgebaseViteBasePath(
    env.VITE_SDKWORK_KNOWLEDGEBASE_BROWSER_BASE_PATH
    || process.env.VITE_SDKWORK_KNOWLEDGEBASE_BROWSER_BASE_PATH,
  );
  const deploymentProfile = (
    env.VITE_SDKWORK_KNOWLEDGEBASE_DEPLOYMENT_PROFILE
    || process.env.VITE_SDKWORK_KNOWLEDGEBASE_DEPLOYMENT_PROFILE
    || 'standalone'
  ).toLowerCase();
  const isStandaloneProfile = deploymentProfile === 'standalone';

  // Build-time guard: refuse to bundle dev-only auth credentials into production.
  // These env vars are dev-only auth form prefill and must never ship to production.
  // See sdkwork-specs/ENVIRONMENT_SPEC.md §3 (VITE_*_AUTH_DEV_* gating).
  if (mode === 'production') {
    const devEmail = env.VITE_SDKWORK_KNOWLEDGEBASE_AUTH_DEV_EMAIL;
    const devPassword = env.VITE_SDKWORK_KNOWLEDGEBASE_AUTH_DEV_PASSWORD;
    if (devEmail || devPassword) {
      throw new Error(
        'VITE_SDKWORK_KNOWLEDGEBASE_AUTH_DEV_* must not be set in production builds. '
        + 'These credentials are dev-only auth form prefill and must not ship to production. '
        + 'Remove them from the build environment before retrying.',
      );
    }
  }

  const platformApiGatewayTarget =
    isStandaloneProfile
      ? (
        env.VITE_SDKWORK_APPBASE_APP_API_BASE_URL
        || process.env.VITE_SDKWORK_APPBASE_APP_API_BASE_URL
        || env.VITE_SDKWORK_KNOWLEDGEBASE_APPLICATION_PUBLIC_HTTP_URL
        || process.env.VITE_SDKWORK_KNOWLEDGEBASE_APPLICATION_PUBLIC_HTTP_URL
        || DEFAULT_PLATFORM_API_GATEWAY_TARGET
      )
      : (
        env.VITE_SDKWORK_KNOWLEDGEBASE_PLATFORM_API_GATEWAY_HTTP_URL
        || process.env.VITE_SDKWORK_KNOWLEDGEBASE_PLATFORM_API_GATEWAY_HTTP_URL
        || env.VITE_SDKWORK_APPBASE_APP_API_BASE_URL
        || process.env.VITE_SDKWORK_APPBASE_APP_API_BASE_URL
        || DEFAULT_PLATFORM_API_GATEWAY_TARGET
      );
  const appApiTarget =
    env.VITE_SDKWORK_KNOWLEDGEBASE_APPLICATION_PUBLIC_HTTP_URL
    || process.env.VITE_SDKWORK_KNOWLEDGEBASE_APPLICATION_PUBLIC_HTTP_URL
    || 'http://127.0.0.1:18081';
  const openApiTarget =
    env.VITE_SDKWORK_KNOWLEDGEBASE_APPLICATION_OPEN_HTTP_URL
    || process.env.VITE_SDKWORK_KNOWLEDGEBASE_APPLICATION_OPEN_HTTP_URL
    || appApiTarget;
  const iamAppApiTarget =
    env.VITE_SDKWORK_IAM_APP_API_BASE_URL
    || process.env.VITE_SDKWORK_IAM_APP_API_BASE_URL
    || platformApiGatewayTarget;

  const appIngressTarget = isStandaloneProfile ? appApiTarget : platformApiGatewayTarget;
  const standaloneProxy = {
    '/app/v3/api': {
      target: appIngressTarget,
      changeOrigin: true,
    },
    '/knowledge/v3/api': {
      target: openApiTarget,
      changeOrigin: true,
    },
  };
  const cloudProxy = {
    '/app/v3/api/oauth': {
      target: iamAppApiTarget,
      changeOrigin: true,
    },
    '/app/v3/api/auth': {
      target: iamAppApiTarget,
      changeOrigin: true,
    },
    '/app/v3/api/knowledge': {
      target: appApiTarget,
      changeOrigin: true,
    },
    '/app/v3/api': {
      target: platformApiGatewayTarget,
      changeOrigin: true,
    },
    '/knowledge/v3/api': {
      target: platformApiGatewayTarget,
      changeOrigin: true,
    },
  };

  return {
    base: browserBasePath,
    plugins: [
      // The bootstrap credential reaches the renderer only through the shared IAM
      // plugin (dev-server HTML injection as
      // `globalThis.__SDKWORK_CREDENTIAL_ENTRY_BOOTSTRAP_ACCESS_TOKEN__`).
      // `define['process.env.SDKWORK_ACCESS_TOKEN']` is NOT a valid handoff
      // (IAM_CREDENTIAL_ENTRY_SPEC.md section 4/5).
      createSdkworkCredentialEntryBootstrapVitePlugin({
        accessToken: bootstrapAccessToken,
        environment: resolveViteEnvironment(mode, process.env),
      }),
      react(),
      tailwindcss(),
      {
        // Dev shadow (BROWSER_RUNTIME_ENV_SPEC section 2-3): serve the
        // per-profile etc/browser source for public/runtime-env.json so a
        // deploy-time document cannot poison the dev server.
        name: 'sdkwork-knowledgebase-pc-runtime-env-dev-shadow',
        configureServer(server) {
          server.middlewares.use('/runtime-env.json', (req, res, next) => {
            if (req.method !== 'GET' && req.method !== 'HEAD') {
              next();
              return;
            }
            const runtimeProfile = resolveViteRuntimeProfile(mode);
            const source = path.join(__dirname, 'etc', 'browser', `runtime-env.${runtimeProfile.profileId}.json`);
            res.setHeader('Content-Type', 'application/json');
            res.end(readFileSync(source, 'utf8'));
          });
        },
      },
      browserSecurityHeadersPlugin(
        // Playwright mode serves the production-shaped bundle for the E2E
        // harness, which points the API base at a local gateway port and
        // fulfills it with page.route mocks; the locked-down production CSP
        // would block those localhost API calls in the browser.
        mode === 'development' || mode.startsWith('playwright'),
      ),
      bundleSizeBudgetPlugin(),
    ],
    build: {
      outDir: resolveBrowserDistOutDir(resolveViteEnvironment(mode, process.env)),
      rollupOptions: {
        output: {
          advancedChunks: {
            groups: CHUNK_GROUPS,
          },
        },
      },
    },
    optimizeDeps: {
      include: [
        'react',
        'react-dom',
        'react-dom/client',
        'react/jsx-dev-runtime',
        'react/jsx-runtime',
        'react-router-dom',
        'lucide-react',
        'i18next',
        'react-i18next',
        'marked',
        'dompurify',
        'clsx',
        'tailwind-merge',
        'html2canvas-pro',
        '@monaco-editor/react',
        '@radix-ui/react-context-menu',
        '@radix-ui/react-dropdown-menu',
        '@tiptap/core',
        '@tiptap/react',
        '@tiptap/react/menus',
        '@tiptap/starter-kit',
        '@tiptap/extension-bubble-menu',
        '@tiptap/extension-image',
        '@tiptap/extension-placeholder',
        'tiptap-markdown',
        'react-pdf',
      ],
      exclude: ['pdfjs-dist'],
    },
    resolve: {
      // `.ts/.tsx` MUST win over `.js`: stale compiled `.js` artifacts next to
      // authored sources would otherwise shadow every source change (this bit
      // the app once — 604 shadow artifacts had to be removed by hand).
      extensions: ['.ts', '.tsx', '.mjs', '.js', '.jsx', '.json'],
      dedupe: [
        'react',
        'react-dom',
        'react-router-dom',
        'i18next',
        'react-i18next',
      ],
      alias: [
        { find: '@', replacement: path.resolve(__dirname, '.') },
        {
          find: /^@sdkwork\/sdkwork-knowledgebase-pc-commons\/(.*)$/,
          replacement: `${path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-commons/src')}/$1`,
        },
        {
          find: /^@sdkwork\/sdkwork-knowledgebase-pc-commons$/,
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-commons/src/index.ts'),
        },
        {
          find: /^@sdkwork\/sdkwork-knowledgebase-pc-knowledgebase\/(.*)$/,
          replacement: `${path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-knowledgebase/src')}/$1`,
        },
        {
          find: /^@sdkwork\/sdkwork-knowledgebase-pc-knowledgebase$/,
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-knowledgebase/src/index.ts'),
        },
        {
          find: /^@sdkwork\/sdkwork-knowledgebase-pc-shell\/(.*)$/,
          replacement: `${path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-shell/src')}/$1`,
        },
        {
          find: /^@sdkwork\/sdkwork-knowledgebase-pc-shell$/,
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-shell/src/index.ts'),
        },
        {
          find: /^sdkwork-knowledgebase-pc-admin-provider$/,
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-admin-provider/src/index.ts'),
        },
        {
          find: /^@sdkwork\/auth-pc-react\/(.*)$/,
          replacement: `${path.resolve(
            iamRoot,
            'apps/sdkwork-iam-pc/packages/sdkwork-auth-pc-react/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/auth-pc-react$/,
          replacement: path.resolve(
            iamRoot,
            'apps/sdkwork-iam-pc/packages/sdkwork-auth-pc-react/src/index.ts',
          ),
        },
        {
          find: /^@sdkwork\/auth-runtime-pc-react\/(.*)$/,
          replacement: `${path.resolve(
            iamRoot,
            'apps/sdkwork-iam-pc/packages/sdkwork-auth-runtime-pc-react/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/auth-runtime-pc-react$/,
          replacement: path.resolve(
            iamRoot,
            'apps/sdkwork-iam-pc/packages/sdkwork-auth-runtime-pc-react/src',
          ),
        },
        {
          find: /^@sdkwork\/knowledgebase-app-sdk\/(.*)$/,
          replacement: `${path.resolve(
            repoRoot,
            'sdks/sdkwork-knowledgebase-app-sdk/sdkwork-knowledgebase-app-sdk-typescript/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/knowledgebase-app-sdk$/,
          replacement: path.resolve(
            repoRoot,
            'sdks/sdkwork-knowledgebase-app-sdk/sdkwork-knowledgebase-app-sdk-typescript/src/index.ts',
          ),
        },
        {
          find: /^@sdkwork\/iam-app-sdk\/(.*)$/,
          replacement: `${path.resolve(
            iamRoot,
            'sdks/sdkwork-iam-app-sdk/sdkwork-iam-app-sdk-typescript/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/iam-app-sdk$/,
          replacement: path.resolve(
            iamRoot,
            'sdks/sdkwork-iam-app-sdk/sdkwork-iam-app-sdk-typescript/src/index.ts',
          ),
        },
        {
          find: /^@sdkwork\/appbase-pc-react\/(.*)$/,
          replacement: `${path.resolve(
            appbaseRoot,
            'packages/pc-react/foundation/sdkwork-appbase-pc-react/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/appbase-pc-react$/,
          replacement: path.resolve(
            appbaseRoot,
            'packages/pc-react/foundation/sdkwork-appbase-pc-react/src/index.ts',
          ),
        },
        {
          find: /^@sdkwork\/iam-contracts\/(.*)$/,
          replacement: `${path.resolve(
            iamRoot,
            'apps/sdkwork-iam-common/packages/sdkwork-iam-contracts/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/iam-contracts$/,
          replacement: path.resolve(
            iamRoot,
            'apps/sdkwork-iam-common/packages/sdkwork-iam-contracts/src/index.ts',
          ),
        },
        {
          find: /^@sdkwork\/sdk-common\/(.*)$/,
          replacement: `${path.resolve(
            repoRoot,
            '../sdkwork-sdk-commons/sdkwork-sdk-common-typescript/src',
          )}/$1`,
        },
        {
          find: /^@sdkwork\/sdk-common$/,
          replacement: path.resolve(
            repoRoot,
            '../sdkwork-sdk-commons/sdkwork-sdk-common-typescript/src/index.ts',
          ),
        },
        {
          find: /^@sdkwork\/ui-pc-react\/(.*)$/,
          replacement: `${path.resolve(repoRoot, '../sdkwork-ui/sdkwork-ui-pc-react/src')}/$1`,
        },
        {
          find: /^@sdkwork\/ui-pc-react$/,
          replacement: path.resolve(repoRoot, '../sdkwork-ui/sdkwork-ui-pc-react/src/index.ts'),
        },
        {
          find: /^@sdkwork\/core-pc-react$/,
          replacement: path.resolve(__dirname, 'src/bootstrap/sdkworkCorePcReactShim.ts'),
        },
        {
          find: /^@sdkwork\/knowledgebase-pc-search$/,
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-search/src/index.ts'),
        },
        {
          find: /^sdkwork-knowledgebase-pc-core\/(.*)$/,
          replacement: `${path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-core/src')}/$1`,
        },
        {
          find: /^sdkwork-knowledgebase-pc-core$/,
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-core/src'),
        },
        {
          find: 'sdkwork-knowledgebase-pc-core/host/hostAdapter',
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-core/src/host/hostAdapter.ts'),
        },
        {
          find: '@sdkwork/sdkwork-knowledgebase-pc-commons/reactKeyedProps',
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-commons/src/reactKeyedProps.ts'),
        },
        {
          find: '@sdkwork/sdkwork-knowledgebase-pc-commons/htmlSanitizer',
          replacement: path.resolve(__dirname, 'packages/sdkwork-knowledgebase-pc-commons/src/htmlSanitizer.ts'),
        },
      ],
    },
    server: {
      port: 5184,
      strictPort: true,
      // HMR is disabled in AI Studio via DISABLE_HMR env var.
      // Do not modifyâfile watching is disabled to prevent flickering during agent edits.
      hmr: process.env.DISABLE_HMR !== 'true',
      // Disable file watching when DISABLE_HMR is true to save CPU during agent edits.
      watch: process.env.DISABLE_HMR === 'true' ? null : {},
      proxy: isStandaloneProfile ? standaloneProxy : cloudProxy,
    },
  };
});
