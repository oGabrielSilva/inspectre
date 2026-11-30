// Fontes empacotadas no build: o app não busca nada no Google Fonts ao abrir.
import '@fontsource-variable/google-sans-flex/opsz.css';
import '@fontsource-variable/google-sans-code';
import '@/assets/css/main.css';

import { createApp } from 'vue';
import { createI18n } from 'vue-i18n';
import { createMemoryHistory, createRouter } from 'vue-router';
import ui from '@nuxt/ui/vue-plugin';

import App from '@/App.vue';
import { DEFAULT_LOCALE, messages, readStoredLocale, resolveInitialLocale } from '@/i18n';

const router = createRouter({
  history: createMemoryHistory(),
  routes: [],
});

const locale = resolveInitialLocale(readStoredLocale(), navigator.languages ?? []);
document.documentElement.lang = locale;

const i18n = createI18n({
  legacy: false,
  locale,
  fallbackLocale: DEFAULT_LOCALE,
  messages,
});

createApp(App).use(router).use(i18n).use(ui).mount('#app');
