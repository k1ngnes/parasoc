import react from '@vitejs/plugin-react'
import { defineConfig } from 'electron-vite'

export default defineConfig({
  main: {},
  preload: {},
  renderer: {
    server: { host: '127.0.0.1' },
    plugins: [
      react(),
      {
        name: 'parasoc-content-security-policy',
        transformIndexHtml(_html, { server }) {
          // Vite's React refresh preamble uses an inline script in development.
          const scriptSources = server ? "'self' 'unsafe-inline'" : "'self'"
          return [
            {
              tag: 'meta',
              attrs: {
                'http-equiv': 'Content-Security-Policy',
                content: `default-src 'self'; script-src ${scriptSources}; object-src 'none'; base-uri 'none'`
              },
              injectTo: 'head-prepend'
            }
          ]
        }
      }
    ]
  }
})
