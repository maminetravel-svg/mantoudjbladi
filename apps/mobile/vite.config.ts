import { paraglideVitePlugin } from '@inlang/paraglide-js'
import { defineConfig } from 'vitest/config'
import tailwindcss from '@tailwindcss/vite'
import adapter from '@sveltejs/adapter-static'
import { sveltekit } from '@sveltejs/kit/vite'

// Set by `tauri android dev` so a device on the LAN can reach the dev server.
const host = process.env.TAURI_DEV_HOST

export default defineConfig({
  clearScreen: false,
  envPrefix: ['VITE_', 'PUBLIC_', 'TAURI_ENV_'],
  server: {
    port: 5173,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: 'ws', host, port: 5183 } : undefined,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  plugins: [
    tailwindcss(),
    sveltekit({
      compilerOptions: {
        runes: ({ filename }) =>
          filename.split(/[/\\]/).includes('node_modules') ? undefined : true,
      },
      // SPA: Tauri serves build/ and every route falls back to index.html.
      adapter: adapter({ fallback: 'index.html' }),
    }),
    paraglideVitePlugin({
      project: './project.inlang',
      outdir: './src/lib/paraglide',
      emitTsDeclarations: true,
      // No locale in URLs: the app stores the choice and falls back to the device language.
      strategy: ['localStorage', 'preferredLanguage', 'baseLocale'],
    }),
  ],
  test: {
    expect: { requireAssertions: true },
    include: ['src/**/*.{test,spec}.{js,ts}'],
    environment: 'node',
  },
})
