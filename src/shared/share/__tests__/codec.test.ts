import { afterEach, describe, expect, it, vi } from 'vitest';

import {
  buildShareUrl,
  decodeReportPayload,
  encodeReportPayload,
  extractPayload,
  isShareLinkSupported,
  LINK_VERSION_PREFIX,
  MAX_JSON_BYTES,
  MAX_PAYLOAD_CHARS,
  ShareLinkError,
  VIEWER_URL,
} from '@/shared/share/codec';

const json = JSON.stringify({ schema: 'inspectre.report/1', texto: 'ação, 漢字, 🚀' }, null, 2);

async function codeOf(promise: Promise<unknown>): Promise<string | undefined> {
  try {
    await promise;
    return undefined;
  } catch (error) {
    expect(error).toBeInstanceOf(ShareLinkError);
    return (error as ShareLinkError).code;
  }
}

describe('codec do link', () => {
  it('ida e volta preserva o texto exato, com acentos e emoji', async () => {
    const payload = await encodeReportPayload(json);
    expect(payload.startsWith(LINK_VERSION_PREFIX)).toBe(true);
    expect(await decodeReportPayload(payload)).toBe(json);
  });

  it('usa só caracteres seguros para URL (base64url, sem padding)', async () => {
    const payload = await encodeReportPayload(json.repeat(20));
    expect(payload.slice(LINK_VERSION_PREFIX.length)).toMatch(/^[A-Za-z0-9_-]+$/);
  });

  it('comprime: texto repetitivo vira um link bem menor', async () => {
    const big = json.repeat(50);
    const payload = await encodeReportPayload(big);
    expect(payload.length).toBeLessThan(big.length / 5);
  });

  it('põe o relatório depois do #, que o navegador não envia ao servidor', async () => {
    const payload = await encodeReportPayload(json);
    const url = buildShareUrl(payload);
    expect(url).toBe(`${VIEWER_URL}#${payload}`);
    expect(new URL(url).search).toBe('');
  });

  it('extrai o conteúdo de um link completo, de um #fragmento ou do conteúdo puro', () => {
    expect(extractPayload(`${VIEWER_URL}#v1.abc`)).toBe('v1.abc');
    expect(extractPayload('  #v1.abc \n')).toBe('v1.abc');
    expect(extractPayload('v1.abc')).toBe('v1.abc');
  });

  it('recusa versão desconhecida', async () => {
    expect(await codeOf(decodeReportPayload('v9.abc'))).toBe('version');
    expect(await codeOf(decodeReportPayload('qualquer coisa'))).toBe('format');
  });

  it('recusa base64 inválido e dados corrompidos', async () => {
    expect(await codeOf(decodeReportPayload('v1.@@@'))).toBe('format');
    const payload = await encodeReportPayload(json);
    const tampered = `${payload.slice(0, -6)}AAAAAA`;
    expect(await codeOf(decodeReportPayload(tampered))).toBe('corrupt');
  });

  it('recusa link grande demais antes de descomprimir', async () => {
    const huge = `${LINK_VERSION_PREFIX}${'A'.repeat(MAX_PAYLOAD_CHARS + 1)}`;
    expect(await codeOf(decodeReportPayload(huge))).toBe('too-large');
  });

  it('para de descomprimir quando o conteúdo passa do limite (bomba de compressão)', async () => {
    // Montado à mão: o encoder do app se recusa a gerar algo assim.
    const raw = new TextEncoder().encode(' '.repeat(MAX_JSON_BYTES * 4));
    const zipped = new Uint8Array(
      await new Response(
        new Blob([raw]).stream().pipeThrough(new CompressionStream('deflate')),
      ).arrayBuffer(),
    );
    const base64 = btoa(String.fromCharCode(...zipped))
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=+$/, '');
    const bomb = `${LINK_VERSION_PREFIX}${base64}`;
    expect(bomb.length).toBeLessThan(MAX_PAYLOAD_CHARS);
    expect(await codeOf(decodeReportPayload(bomb))).toBe('too-large');
  });

  it('recusa gerar link de relatório grande demais', async () => {
    expect(await codeOf(encodeReportPayload(' '.repeat(MAX_JSON_BYTES + 1)))).toBe('too-large');
  });
});

describe('sem CompressionStream (WebKitGTK antigo)', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('avisa que o recurso não existe, com código próprio', async () => {
    const payload = await encodeReportPayload(json);
    vi.stubGlobal('CompressionStream', undefined);
    vi.stubGlobal('DecompressionStream', undefined);

    expect(isShareLinkSupported()).toBe(false);
    expect(await codeOf(encodeReportPayload(json))).toBe('unsupported');
    expect(await codeOf(decodeReportPayload(payload))).toBe('unsupported');
  });

  it('com o recurso presente, está disponível', () => {
    expect(isShareLinkSupported()).toBe(true);
  });
});
