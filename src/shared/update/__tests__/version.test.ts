import { describe, expect, it, vi } from 'vitest';

import {
  CHECK_INTERVAL_MS,
  checkLatestRelease,
  compareVersions,
  evaluateRelease,
  LATEST_RELEASE_URL,
  shouldCheckNow,
} from '@/shared/update/version';

describe('compareVersions', () => {
  it('versões iguais dão 0, com ou sem o v', () => {
    expect(compareVersions('0.3.1', '0.3.1')).toBe(0);
    expect(compareVersions('v0.3.1', '0.3.1')).toBe(0);
    expect(compareVersions('V1.2.3', 'v1.2.3')).toBe(0);
  });

  it('maior e menor', () => {
    expect(compareVersions('0.4.0', '0.3.1')).toBe(1);
    expect(compareVersions('0.3.1', '0.4.0')).toBe(-1);
    expect(compareVersions('1.0.0', '0.99.99')).toBe(1);
    expect(compareVersions('0.3.2', '0.3.10')).toBe(-1);
  });

  it('compara números, não texto: 0.10.0 > 0.9.0', () => {
    expect(compareVersions('0.10.0', '0.9.0')).toBe(1);
    expect(compareVersions('v0.9.0', 'v0.10.0')).toBe(-1);
  });

  it('pré-lançamento fica abaixo da versão final', () => {
    expect(compareVersions('1.0.0-rc.1', '1.0.0')).toBe(-1);
    expect(compareVersions('1.0.0', '1.0.0-rc.1')).toBe(1);
    expect(compareVersions('1.0.0+build.5', '1.0.0')).toBe(0);
  });

  it('devolve null para o que não é semver', () => {
    expect(compareVersions('', '0.3.1')).toBeNull();
    expect(compareVersions('latest', '0.3.1')).toBeNull();
    expect(compareVersions('0.3', '0.3.1')).toBeNull();
    expect(compareVersions('0.3.1', 'v0.3.x')).toBeNull();
  });
});

describe('evaluateRelease', () => {
  const release = (tag: unknown) => ({
    tag_name: tag,
    html_url: `https://github.com/oGabrielSilva/inspectre/releases/tag/${String(tag)}`,
  });

  it('mesma versão: está atualizado', () => {
    expect(evaluateRelease('0.3.1', release('v0.3.1'))).toEqual({
      kind: 'upToDate',
      latest: '0.3.1',
    });
  });

  it('versão maior no GitHub: há atualização, com a tag para abrir a página', () => {
    expect(evaluateRelease('0.3.1', release('v0.4.0'))).toEqual({
      kind: 'available',
      version: '0.4.0',
      tag: 'v0.4.0',
    });
  });

  it('versão menor no GitHub (build local adiantado): está atualizado', () => {
    expect(evaluateRelease('0.5.0', release('v0.4.0'))).toEqual({
      kind: 'upToDate',
      latest: '0.4.0',
    });
  });

  it('resposta sem tag ou com tag inválida vira erro', () => {
    expect(evaluateRelease('0.3.1', {})).toEqual({ kind: 'error', reason: 'invalid' });
    expect(evaluateRelease('0.3.1', null)).toEqual({ kind: 'error', reason: 'invalid' });
    expect(evaluateRelease('0.3.1', release(42))).toEqual({ kind: 'error', reason: 'invalid' });
    expect(evaluateRelease('0.3.1', release('nightly'))).toEqual({
      kind: 'error',
      reason: 'invalid',
    });
  });
});

describe('checkLatestRelease', () => {
  const ok = (body: unknown) =>
    vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status: 200 }));

  it('consulta só o endpoint da última release, sem credenciais nem cabeçalhos extras', async () => {
    const fetchFn = ok({ tag_name: 'v0.4.0' });
    await checkLatestRelease('0.3.1', fetchFn);

    expect(fetchFn).toHaveBeenCalledOnce();
    const [url, init] = fetchFn.mock.calls[0] as [string, RequestInit];
    expect(url).toBe(LATEST_RELEASE_URL);
    expect(url).toBe('https://api.github.com/repos/oGabrielSilva/inspectre/releases/latest');
    expect(init.method ?? 'GET').toBe('GET');
    expect(init.body).toBeUndefined();
    expect(init.credentials).toBe('omit');
    expect(init.referrerPolicy).toBe('no-referrer');
    // O User-Agent é o da webview (`Inspectre/<versão>`, em tauri.conf.json): o fetch do
    // Chromium ignora esse cabeçalho, e no WebKit ele forçaria um preflight de CORS.
    expect([...new Headers(init.headers).keys()]).toEqual(['accept']);
  });

  it('devolve a versão nova', async () => {
    await expect(checkLatestRelease('0.3.1', ok({ tag_name: 'v0.4.0' }))).resolves.toEqual({
      kind: 'available',
      version: '0.4.0',
      tag: 'v0.4.0',
    });
  });

  it('erro de rede vira offline, sem lançar', async () => {
    const fetchFn = vi.fn().mockRejectedValue(new TypeError('Failed to fetch'));
    await expect(checkLatestRelease('0.3.1', fetchFn)).resolves.toEqual({
      kind: 'error',
      reason: 'offline',
    });
  });

  it('403 e 429 viram limite de consultas', async () => {
    for (const status of [403, 429]) {
      const fetchFn = vi.fn().mockResolvedValue(new Response('{}', { status }));
      await expect(checkLatestRelease('0.3.1', fetchFn)).resolves.toEqual({
        kind: 'error',
        reason: 'rateLimited',
      });
    }
  });

  it('outros status (404 sem release, 500) viram indisponível', async () => {
    for (const status of [404, 500]) {
      const fetchFn = vi.fn().mockResolvedValue(new Response('{}', { status }));
      await expect(checkLatestRelease('0.3.1', fetchFn)).resolves.toEqual({
        kind: 'error',
        reason: 'unavailable',
      });
    }
  });

  it('corpo que não é JSON vira inválido', async () => {
    const fetchFn = vi.fn().mockResolvedValue(new Response('<html>', { status: 200 }));
    await expect(checkLatestRelease('0.3.1', fetchFn)).resolves.toEqual({
      kind: 'error',
      reason: 'invalid',
    });
  });
});

describe('shouldCheckNow', () => {
  const now = Date.parse('2026-11-30T12:00:00Z');

  it('nunca checou: checa', () => {
    expect(shouldCheckNow({ enabled: true, lastCheckedAt: null, now })).toBe(true);
  });

  it('desligado: nunca checa', () => {
    expect(shouldCheckNow({ enabled: false, lastCheckedAt: null, now })).toBe(false);
    expect(
      shouldCheckNow({ enabled: false, lastCheckedAt: now - 10 * CHECK_INTERVAL_MS, now }),
    ).toBe(false);
  });

  it('respeita o intervalo de 24 h', () => {
    expect(CHECK_INTERVAL_MS).toBe(24 * 60 * 60 * 1000);
    expect(shouldCheckNow({ enabled: true, lastCheckedAt: now - 60_000, now })).toBe(false);
    expect(shouldCheckNow({ enabled: true, lastCheckedAt: now - CHECK_INTERVAL_MS + 1, now })).toBe(
      false,
    );
    expect(shouldCheckNow({ enabled: true, lastCheckedAt: now - CHECK_INTERVAL_MS, now })).toBe(
      true,
    );
  });

  it('relógio voltou para trás: checa em vez de esperar para sempre', () => {
    expect(shouldCheckNow({ enabled: true, lastCheckedAt: now + CHECK_INTERVAL_MS, now })).toBe(
      true,
    );
  });
});
