import { describe, expect, it } from 'vitest';

import {
  DEFAULT_UPDATE_PREFS,
  readUpdatePrefs,
  UPDATE_PREFS_STORAGE_KEY,
  writeUpdatePrefs,
} from '@/shared/update/prefs';

function memoryStorage(initial?: Record<string, string>) {
  const data = new Map(Object.entries(initial ?? {}));
  return {
    data,
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
  };
}

describe('preferências da checagem de atualização', () => {
  it('padrão: checagem automática ligada e nunca checou', () => {
    expect(DEFAULT_UPDATE_PREFS).toEqual({ auto: true, lastCheckedAt: null, latest: null });
    expect(readUpdatePrefs(memoryStorage())).toEqual(DEFAULT_UPDATE_PREFS);
  });

  it('grava e lê pela chave do app', () => {
    const storage = memoryStorage();
    const prefs = { auto: false, lastCheckedAt: 1234, latest: { version: '0.4.0', tag: 'v0.4.0' } };
    writeUpdatePrefs(prefs, storage);
    expect(storage.data.has(UPDATE_PREFS_STORAGE_KEY)).toBe(true);
    expect(readUpdatePrefs(storage)).toEqual(prefs);
  });

  it('ignora conteúdo corrompido ou de outro formato', () => {
    expect(readUpdatePrefs(memoryStorage({ [UPDATE_PREFS_STORAGE_KEY]: '{oops' }))).toEqual(
      DEFAULT_UPDATE_PREFS,
    );
    expect(
      readUpdatePrefs(
        memoryStorage({
          [UPDATE_PREFS_STORAGE_KEY]: JSON.stringify({
            auto: 'sim',
            lastCheckedAt: 'ontem',
            latest: 3,
          }),
        }),
      ),
    ).toEqual(DEFAULT_UPDATE_PREFS);
  });

  it('não quebra quando o armazenamento está bloqueado', () => {
    const blocked = {
      getItem: () => {
        throw new Error('SecurityError');
      },
      setItem: () => {
        throw new Error('SecurityError');
      },
    };
    expect(readUpdatePrefs(blocked)).toEqual(DEFAULT_UPDATE_PREFS);
    expect(() => writeUpdatePrefs(DEFAULT_UPDATE_PREFS, blocked)).not.toThrow();
  });
});
