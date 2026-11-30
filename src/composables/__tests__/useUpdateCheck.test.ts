// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { CHECK_INTERVAL_MS } from '@/shared/update/version';

const invoke = vi.fn();
const getVersion = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: () => getVersion() }));

const KEY = 'inspectre.updateCheck';
const NOW = Date.parse('2026-11-30T12:00:00Z');

function release(tag: string) {
  return new Response(JSON.stringify({ tag_name: tag }), { status: 200 });
}

async function setup() {
  const { useUpdateCheck } = await import('@/composables/useUpdateCheck');
  return useUpdateCheck({ now: () => NOW });
}

describe('useUpdateCheck', () => {
  beforeEach(() => {
    vi.resetModules();
    vi.unstubAllGlobals();
    invoke.mockReset();
    getVersion.mockReset().mockResolvedValue('0.3.1');
    localStorage.clear();
  });

  it('lê a versão em runtime e checa ao abrir quando nunca checou', async () => {
    const fetchMock = vi.fn().mockResolvedValue(release('v0.4.0'));
    vi.stubGlobal('fetch', fetchMock);
    const update = await setup();

    await update.init();

    expect(update.version.value).toBe('0.3.1');
    expect(fetchMock).toHaveBeenCalledOnce();
    expect(update.available.value).toEqual({ version: '0.4.0', tag: 'v0.4.0' });
    expect(JSON.parse(localStorage.getItem(KEY)!)).toMatchObject({
      auto: true,
      lastCheckedAt: NOW,
      latest: { version: '0.4.0', tag: 'v0.4.0' },
    });
  });

  it('não checa de novo dentro de 24 h, mas mantém o aviso salvo', async () => {
    localStorage.setItem(
      KEY,
      JSON.stringify({
        auto: true,
        lastCheckedAt: NOW - CHECK_INTERVAL_MS / 2,
        latest: { version: '0.4.0', tag: 'v0.4.0' },
      }),
    );
    const fetchMock = vi.fn();
    vi.stubGlobal('fetch', fetchMock);
    const update = await setup();

    await update.init();

    expect(fetchMock).not.toHaveBeenCalled();
    expect(update.available.value).toEqual({ version: '0.4.0', tag: 'v0.4.0' });
  });

  it('depois de atualizar o app, o aviso salvo some sozinho', async () => {
    getVersion.mockResolvedValue('0.4.0');
    localStorage.setItem(
      KEY,
      JSON.stringify({
        auto: true,
        lastCheckedAt: NOW,
        latest: { version: '0.4.0', tag: 'v0.4.0' },
      }),
    );
    vi.stubGlobal('fetch', vi.fn());
    const update = await setup();

    await update.init();

    expect(update.available.value).toBeNull();
  });

  it('com a checagem automática desligada, não acessa a rede ao abrir', async () => {
    localStorage.setItem(KEY, JSON.stringify({ auto: false, lastCheckedAt: null, latest: null }));
    const fetchMock = vi.fn();
    vi.stubGlobal('fetch', fetchMock);
    const update = await setup();

    await update.init();

    expect(fetchMock).not.toHaveBeenCalled();
    expect(update.auto.value).toBe(false);
  });

  it('falha na checagem automática fica em silêncio e não adia a próxima', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')));
    const update = await setup();

    await update.init();

    expect(update.result.value).toBeNull();
    expect(localStorage.getItem(KEY)).toBeNull();
  });

  it('a checagem manual mostra o erro e o resultado', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(new Response('{}', { status: 429 }))
      .mockResolvedValueOnce(release('v0.3.1'));
    vi.stubGlobal('fetch', fetchMock);
    localStorage.setItem(KEY, JSON.stringify({ auto: false, lastCheckedAt: null, latest: null }));
    const update = await setup();
    await update.init();

    await update.checkNow();
    expect(update.result.value).toEqual({ kind: 'error', reason: 'rateLimited' });

    await update.checkNow();
    expect(update.result.value).toEqual({ kind: 'upToDate', latest: '0.3.1' });
    expect(update.available.value).toBeNull();
  });

  it('desligar a checagem automática fica salvo', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(release('v0.3.1')));
    const update = await setup();
    await update.init();

    update.setAuto(false);

    expect(update.auto.value).toBe(false);
    expect(JSON.parse(localStorage.getItem(KEY)!).auto).toBe(false);
  });

  it('abre a página da release pelo backend, com a tag', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(release('v0.4.0')));
    invoke.mockResolvedValue(undefined);
    const update = await setup();
    await update.init();

    await update.openRelease();

    expect(invoke).toHaveBeenCalledWith('open_release_page', { tag: 'v0.4.0' });
  });
});
