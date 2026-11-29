import { fileURLToPath } from 'node:url';
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
  base: './',
  plugins: [vue()],
  publicDir: fileURLToPath(new URL('../assets/', import.meta.url)),
  optimizeDeps: { exclude: ['yugioh-card-rs'] },
});
