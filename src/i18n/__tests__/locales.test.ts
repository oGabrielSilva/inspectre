import { describe, expect, it } from 'vitest';

import { messages, resolveInitialLocale, SUPPORTED_LOCALES } from '@/i18n';

function flatKeys(value: unknown, prefix = ''): string[] {
  if (value === null || typeof value !== 'object') return [prefix];
  return Object.entries(value as Record<string, unknown>).flatMap(([key, child]) =>
    flatKeys(child, prefix ? `${prefix}.${key}` : key),
  );
}

describe('mensagens', () => {
  it('suporta pt-BR e en', () => {
    expect(SUPPORTED_LOCALES).toEqual(['pt-BR', 'en']);
  });

  it('en tem exatamente as mesmas chaves que pt-BR', () => {
    const base = flatKeys(messages['pt-BR']).sort();
    const en = flatKeys(messages.en).sort();
    expect(en).toEqual(base);
  });

  it('nenhuma tradução em inglês fica vazia', () => {
    const empty = flatKeys(messages.en).filter((key) => {
      const value = key
        .split('.')
        .reduce<unknown>((node, part) => (node as Record<string, unknown>)[part], messages.en);
      return typeof value !== 'string' || value.trim() === '';
    });
    expect(empty).toEqual([]);
  });

  it('os placeholders de cada mensagem batem entre os idiomas', () => {
    const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
    const lookup = (root: unknown, key: string) =>
      key.split('.').reduce<unknown>((node, part) => (node as Record<string, unknown>)[part], root);
    const mismatched = flatKeys(messages['pt-BR']).filter((key) => {
      const pt = lookup(messages['pt-BR'], key) as string;
      const en = lookup(messages.en, key) as string;
      return placeholders(pt).join() !== placeholders(en).join();
    });
    expect(mismatched).toEqual([]);
  });
});

describe('resolveInitialLocale', () => {
  it('usa o idioma salvo quando ele é suportado', () => {
    expect(resolveInitialLocale('en', ['pt-BR'])).toBe('en');
    expect(resolveInitialLocale('pt-BR', ['en-US'])).toBe('pt-BR');
  });

  it('ignora um idioma salvo desconhecido e segue o sistema', () => {
    expect(resolveInitialLocale('fr', ['en-GB'])).toBe('en');
  });

  it('casa o idioma do sistema pelo prefixo', () => {
    expect(resolveInitialLocale(null, ['pt-PT'])).toBe('pt-BR');
    expect(resolveInitialLocale(null, ['en-US', 'pt-BR'])).toBe('en');
  });

  it('cai em pt-BR quando nada casa', () => {
    expect(resolveInitialLocale(null, ['de-DE', 'ja'])).toBe('pt-BR');
    expect(resolveInitialLocale(null, [])).toBe('pt-BR');
  });
});

describe('idioma salvo', () => {
  it('lê e grava pela chave do app', async () => {
    const { readStoredLocale, storeLocale, LOCALE_STORAGE_KEY } = await import('@/i18n');
    const data = new Map<string, string>();
    const storage = {
      getItem: (k: string) => data.get(k) ?? null,
      setItem: (k: string, v: string) => void data.set(k, v),
    };
    storeLocale('en', storage);
    expect(data.get(LOCALE_STORAGE_KEY)).toBe('en');
    expect(readStoredLocale(storage)).toBe('en');
  });

  it('não quebra quando o armazenamento está bloqueado', async () => {
    const { readStoredLocale, storeLocale } = await import('@/i18n');
    const blocked = {
      getItem: () => {
        throw new Error('bloqueado');
      },
      setItem: () => {
        throw new Error('bloqueado');
      },
    };
    expect(readStoredLocale(blocked)).toBeNull();
    expect(() => storeLocale('en', blocked)).not.toThrow();
  });
});
