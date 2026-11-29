export const SUPPORTED_LOCALES = ['pt-BR', 'en'] as const;

export type AppLocale = (typeof SUPPORTED_LOCALES)[number];

export const DEFAULT_LOCALE: AppLocale = 'pt-BR';

type MessageTree = { [key: string]: string | MessageTree };

// Cada arquivo `locales/<idioma>/<feature>.json` vira o namespace `<feature>`.
// Um arquivo novo entra sozinho, sem editar este módulo.
const files = import.meta.glob<MessageTree>('./locales/*/*.json', {
  eager: true,
  import: 'default',
});

function buildMessages(): Record<AppLocale, MessageTree> {
  const result = Object.fromEntries(SUPPORTED_LOCALES.map((locale) => [locale, {}])) as Record<
    AppLocale,
    MessageTree
  >;
  for (const [path, content] of Object.entries(files)) {
    const match = /\.\/locales\/([^/]+)\/([^/]+)\.json$/.exec(path);
    if (!match) continue;
    const [, locale, namespace] = match;
    if (!isSupportedLocale(locale)) continue;
    result[locale][namespace] = content;
  }
  return result;
}

export const messages = buildMessages();

export function isSupportedLocale(value: unknown): value is AppLocale {
  return typeof value === 'string' && (SUPPORTED_LOCALES as readonly string[]).includes(value);
}

/**
 * Escolhe o idioma inicial: o salvo pelo usuário, se for suportado; senão o
 * primeiro idioma do sistema que casa pelo prefixo (`pt-PT` vira `pt-BR`);
 * senão pt-BR.
 */
export function resolveInitialLocale(
  stored: string | null,
  systemLanguages: readonly string[],
): AppLocale {
  if (isSupportedLocale(stored)) return stored;
  for (const language of systemLanguages) {
    const prefix = language.toLowerCase().split('-')[0];
    const match = SUPPORTED_LOCALES.find((locale) => locale.toLowerCase().split('-')[0] === prefix);
    if (match) return match;
  }
  return DEFAULT_LOCALE;
}

export const LOCALE_STORAGE_KEY = 'inspectre.locale';

type LocaleStorage = Pick<Storage, 'getItem' | 'setItem'>;

function defaultStorage(): LocaleStorage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

export function readStoredLocale(storage = defaultStorage()): string | null {
  try {
    return storage?.getItem(LOCALE_STORAGE_KEY) ?? null;
  } catch {
    return null;
  }
}

/** Preferência por máquina; se o armazenamento falhar, só não persiste. */
export function storeLocale(locale: AppLocale, storage = defaultStorage()): void {
  try {
    storage?.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    // Sem armazenamento o idioma vale só para esta sessão.
  }
}
