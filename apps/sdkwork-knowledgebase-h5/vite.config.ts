import { resolveBrowserDistOutDir } from '../../../sdkwork-specs/tools/browser-dist-layout.mjs';
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const appRoot = path.dirname(fileURLToPath(import.meta.url));

const PROFILE_MODE_PATTERN = /^(standalone|cloud)\.(development|test|staging|demo|production)$/u;

/** Resolve the selected lifecycle environment from the profile-shaped Vite mode. */
function resolveViteEnvironment(mode: string | undefined, processEnv = process.env) {
  const profileMatch = /^(standalone|cloud)\.(development|test|staging|production|demo)$/u.exec(mode ?? '');
  if (profileMatch?.[2]) {
    return profileMatch[2];
  }
  const fromProcess = processEnv.SDKWORK_ENVIRONMENT ?? '';
  return ['development', 'test', 'staging', 'demo', 'production'].includes(fromProcess)
    ? fromProcess
    : 'production';
}

export default defineConfig(({ mode }) => ({
  // React must resolve to one instance: a second copy makes every hook in it read a null dispatcher.
  resolve: { dedupe: ['react', 'react-dom'] },
  build: {
    outDir: resolveBrowserDistOutDir(resolveViteEnvironment(mode, process.env)),
    emptyOutDir: true,
  },
  plugins: [
    react(),
    tailwindcss(),
    {
      // Dev shadow (BROWSER_RUNTIME_ENV_SPEC section 2-3): serve the
      // per-profile etc/browser source for public/runtime-env.json so a
      // deploy-time document cannot poison the dev server.
      name: 'sdkwork-knowledgebase-h5-runtime-env-dev-shadow',
      configureServer(server) {
        server.middlewares.use('/runtime-env.json', (req, res, next) => {
          if (req.method !== 'GET' && req.method !== 'HEAD') {
            next();
            return;
          }
          const profileId = PROFILE_MODE_PATTERN.test(mode) ? mode : 'standalone.development';
          const source = path.join(appRoot, 'etc', 'browser', `runtime-env.${profileId}.json`);
          res.setHeader('Content-Type', 'application/json');
          res.end(readFileSync(source, 'utf8'));
        });
      },
    },
  ],
  server: { port: 5197, host: '127.0.0.1' },
}));
