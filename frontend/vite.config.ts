import { fileURLToPath, URL } from 'node:url'
import { defineConfig } from 'vitest/config'
import vue from '@vitejs/plugin-vue'
import { pwaPlugin } from './pwa/vite-plugin'

/** Emergency switch (README "Service worker → Kill switch"): build with MC_SW_KILL=1. */
const swKill = process.env.MC_SW_KILL === '1'

export default defineConfig({
  plugins: [vue(), pwaPlugin({ kill: swKill })],
  resolve: {
    alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) },
  },
  define: {
    __VUE_I18N_FULL_INSTALL__: true,
    __VUE_I18N_LEGACY_API__: false,
    __INTLIFY_PROD_DEVTOOLS__: false,
    __MC_SW_KILL__: JSON.stringify(swKill),
  },
  server: {
    proxy: { '/api': { target: process.env.API_URL || 'http://localhost:8080', changeOrigin: false, ws: true } },
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['tests/setup.ts'],
    include: ['tests/**/*.spec.ts'],
  },
})
