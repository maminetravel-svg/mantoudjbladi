import { defineConfig } from 'vite'
import tailwindcss from '@tailwindcss/vite'
import adapter from '@sveltejs/adapter-static'
import { sveltekit } from '@sveltejs/kit/vite'

export default defineConfig({
  plugins: [
    tailwindcss(),
    sveltekit({
      compilerOptions: { runes: true },
      // Fully prerendered; `/l/*` falls back to the client-rendered shell.
      adapter: adapter({ fallback: '404.html' }),
      prerender: { entries: ['*', '/ar', '/fr'] },
    }),
  ],
})
