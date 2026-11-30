import ui from '@nuxt/ui/vite';
import vue from '@vitejs/plugin-vue';
import { defineConfig, type Plugin } from 'vite';

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// O @iconify/vue vem configurado com os servidores públicos da API do Iconify. Com todos os ícones empacotados
// eles nunca são usados, mas ficariam no bundle. Sem servidor, o Iconify não tem como buscar ícone nenhum: um
// ícone que faltar no bundle simplesmente não aparece, em vez de sair para a internet.
function noIconifyApi(): Plugin {
  const defaults = 'resources: ["https://api.iconify.design", "https://api2.iconify.design"]';
  return {
    name: 'inspectre:sem-api-do-iconify',
    enforce: 'pre',
    transform(code, id) {
      if (!id.includes('@iconify/vue') || !code.includes('api.iconify.design')) return null;
      if (!code.includes(defaults)) {
        this.error(
          '@iconify/vue mudou a configuração padrão da API: atualize o plugin sem-api-do-iconify.',
        );
      }
      return { code: code.replace(defaults, 'resources: []'), map: null };
    },
  };
}

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [
    noIconifyApi(),
    vue(),
    ui({
      ui: {
        colors: {
          primary: 'teal',
          neutral: 'neutral',
        },
      },
      // Ícones empacotados no build (coleção @iconify-json/lucide): o app não chama a API do Iconify.
      // O scan padrão só lê .vue e afins; .ts entra para ícones citados em listas e composables.
      icon: {
        clientBundle: {
          scan: { globInclude: ['src/**/*.{vue,ts}'] },
        },
      },
    }),
  ],
  resolve: {
    alias: {
      '@': '/src',
    },
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: 'ws',
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ['**/src-tauri/**'],
    },
  },
}));
