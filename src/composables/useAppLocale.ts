import { en, pt_br } from '@nuxt/ui/locale';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import { isSupportedLocale, storeLocale, SUPPORTED_LOCALES, type AppLocale } from '@/i18n';

const NUXT_UI_LOCALES = { 'pt-BR': pt_br, en } as const;

/** Nome de cada idioma escrito nele mesmo, para o seletor. */
const NATIVE_NAMES: Record<AppLocale, string> = { 'pt-BR': 'Português (Brasil)', en: 'English' };

export function useAppLocale() {
  const { locale } = useI18n({ useScope: 'global' });

  const current = computed<AppLocale>(() =>
    isSupportedLocale(locale.value) ? locale.value : 'pt-BR',
  );

  function setLocale(next: AppLocale) {
    locale.value = next;
    document.documentElement.lang = next;
    storeLocale(next);
  }

  const options = SUPPORTED_LOCALES.map((value) => ({ value, label: NATIVE_NAMES[value] }));

  return {
    locale: current,
    uiLocale: computed(() => NUXT_UI_LOCALES[current.value]),
    options,
    setLocale,
  };
}
