// Codec do link compartilhável: o relatório vai inteiro depois do `#`.
//
// O navegador nunca envia o fragmento (`#...`) ao servidor, então a página
// estática que abre o link (GitHub Pages) não recebe o relatório: ele é
// descomprimido e mostrado só no navegador de quem abriu. Formato:
//
//   https://ogabrielsilva.github.io/inspectre/r/#v1.<base64url(zlib(json utf-8))>
//
// O zlib (`deflate`) carrega um Adler-32, que pega link cortado ou corrompido
// sem querer. Não é assinatura: qualquer pessoa pode montar um link falso, e a
// página precisa dizer que o relatório é autodeclarado.

/**
 * Página da landing page que abre o link (`site/app/pages/r.vue`). Ela importa este módulo,
 * então os imports aqui e nos módulos que ele usa precisam ser relativos (sem `@/`).
 */
export const VIEWER_URL = 'https://ogabrielsilva.github.io/inspectre/r/';

/** Versão do formato do link; muda só se a codificação mudar. */
export const LINK_VERSION_PREFIX = 'v1.';

/** Maior conteúdo aceito depois do `#`, antes de descomprimir. */
export const MAX_PAYLOAD_CHARS = 16_384;

/** Maior JSON aceito depois de descomprimir (protege contra bomba de compressão). */
export const MAX_JSON_BYTES = 65_536;

export type ShareLinkErrorCode = 'format' | 'version' | 'corrupt' | 'too-large' | 'unsupported';

export class ShareLinkError extends Error {
  readonly code: ShareLinkErrorCode;

  constructor(code: ShareLinkErrorCode, message?: string) {
    super(message ?? code);
    this.name = 'ShareLinkError';
    this.code = code;
  }
}

/** O link depende de CompressionStream/DecompressionStream (faltam em WebKitGTK antigo). */
export function isShareLinkSupported(): boolean {
  return (
    typeof globalThis.CompressionStream === 'function' &&
    typeof globalThis.DecompressionStream === 'function'
  );
}

export async function encodeReportPayload(json: string): Promise<string> {
  if (!isShareLinkSupported()) throw new ShareLinkError('unsupported');
  const bytes = new TextEncoder().encode(json);
  if (bytes.byteLength > MAX_JSON_BYTES) throw new ShareLinkError('too-large');
  const compressed = await pipeThrough(bytes, new CompressionStream('deflate'));
  const payload = `${LINK_VERSION_PREFIX}${toBase64Url(compressed)}`;
  if (payload.length > MAX_PAYLOAD_CHARS) throw new ShareLinkError('too-large');
  return payload;
}

export async function decodeReportPayload(payload: string): Promise<string> {
  const match = /^v(\d+)\./.exec(payload);
  if (!match) throw new ShareLinkError('format');
  if (`v${match[1]}.` !== LINK_VERSION_PREFIX) throw new ShareLinkError('version');
  if (payload.length > MAX_PAYLOAD_CHARS) throw new ShareLinkError('too-large');
  if (!isShareLinkSupported()) throw new ShareLinkError('unsupported');

  const compressed = fromBase64Url(payload.slice(LINK_VERSION_PREFIX.length));
  let bytes: Uint8Array;
  try {
    bytes = await pipeThrough(compressed, new DecompressionStream('deflate'), MAX_JSON_BYTES);
  } catch (error) {
    if (error instanceof ShareLinkError) throw error;
    throw new ShareLinkError('corrupt');
  }
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    throw new ShareLinkError('corrupt');
  }
}

export function buildShareUrl(payload: string): string {
  return `${VIEWER_URL}#${payload}`;
}

/** Aceita o link completo, só o `#fragmento` ou só o conteúdo. */
export function extractPayload(input: string): string {
  const trimmed = input.trim();
  const hash = trimmed.indexOf('#');
  return hash >= 0 ? trimmed.slice(hash + 1) : trimmed;
}

async function pipeThrough(
  input: Uint8Array,
  transform: CompressionStream | DecompressionStream,
  maxBytes = Number.POSITIVE_INFINITY,
): Promise<Uint8Array> {
  const writer = transform.writable.getWriter();
  // Erros de escrita reaparecem na leitura; aqui só evitam rejeição solta.
  // A cópia garante um ArrayBuffer comum, que o TypeScript 6 da landing page exige.
  writer.write(new Uint8Array(input)).catch(() => undefined);
  writer.close().catch(() => undefined);

  const reader = transform.readable.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    total += value.byteLength;
    if (total > maxBytes) {
      await reader.cancel().catch(() => undefined);
      throw new ShareLinkError('too-large');
    }
    chunks.push(value);
  }

  const out = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    out.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return out;
}

function toBase64Url(bytes: Uint8Array): string {
  let binary = '';
  const step = 0x8000;
  for (let i = 0; i < bytes.length; i += step) {
    binary += String.fromCharCode(...bytes.subarray(i, i + step));
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function fromBase64Url(text: string): Uint8Array {
  if (!/^[A-Za-z0-9_-]+$/.test(text)) throw new ShareLinkError('format');
  const base64 = text.replace(/-/g, '+').replace(/_/g, '/');
  let binary: string;
  try {
    binary = atob(base64.padEnd(Math.ceil(base64.length / 4) * 4, '='));
  } catch {
    throw new ShareLinkError('format');
  }
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  return bytes;
}
