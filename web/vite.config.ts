import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import pkg from './package.json' with { type: 'json' }

export default defineConfig(({ mode }) => {
  const preview = mode === 'pages'
  return {
    // GitHub Pages project sites are served from /<repository>/.
    base: preview ? '/wasmline-ui/' : '/',
    plugins: [vue()],
    define: {
      __APP_VERSION__: JSON.stringify(pkg.version),
      __PREVIEW__: JSON.stringify(preview),
    },
    server: {
      port: 5173,
      proxy: {
        '/api': {
          target: 'http://127.0.0.1:3475',
          changeOrigin: true,
        },
      },
    },
    build: {
      outDir: 'dist',
      emptyOutDir: true,
      chunkSizeWarningLimit: 700,
      rollupOptions: {
        output: {
          manualChunks(id) {
            if (id.includes('node_modules/echarts') || id.includes('node_modules/zrender')) {
              return 'echarts'
            }
            if (id.includes('node_modules/lucide-vue-next')) {
              return 'icons'
            }
            if (id.includes('node_modules/vue') || id.includes('node_modules/pinia')) {
              return 'vue-vendor'
            }
          },
        },
      },
    },
    test: {
      environment: 'jsdom',
    },
  }
})
