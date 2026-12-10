import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vite'

// Dev: proxy giống Caddyfile để cookie HttpOnly chạy cùng origin (localhost:5173).
// Thứ tự quan trọng: /api/v1/admin phải đứng trước /api.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } }, // '@/lib/utils' trong mã Magic UI
  server: {
    proxy: {
      '/api/v1/admin': 'http://localhost:8002',
      '/api': 'http://localhost:8001',
      '/ws': { target: 'ws://localhost:8001', ws: true },
      '/uploads': 'http://localhost',
    },
  },
})
