import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
    plugins: [vue()],
    server: {
        port: 3000,
        host: true,
        watch: {
            ignored: ['**/src-tauri/target/**']
        }
    },
    build: {
        rollupOptions: {
            output: {
                manualChunks: {
                    'naive-ui': ['naive-ui'],
                    'xlsx': ['xlsx'],
                    'vue-vendor': ['vue']
                }
            }
        }
    }
})