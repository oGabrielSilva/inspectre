/**
 * Checagem de atualização: só avisa que existe uma versão nova, não baixa nem
 * instala nada. A única requisição é um GET anônimo ao endpoint público da
 * última release do GitHub (que já exclui rascunhos e pré-lançamentos).
 */

export const LATEST_RELEASE_URL =
  'https://api.github.com/repos/oGabrielSilva/inspectre/releases/latest';

/** A checagem automática roda no máximo uma vez a cada 24 h. */
export const CHECK_INTERVAL_MS = 24 * 60 * 60 * 1000;

export type UpdateErrorReason = 'offline' | 'rateLimited' | 'unavailable' | 'invalid';

export type UpdateCheckResult =
  | { kind: 'upToDate'; latest: string }
  | { kind: 'available'; version: string; tag: string }
  | { kind: 'error'; reason: UpdateErrorReason };

type ParsedVersion = { core: [number, number, number]; prerelease: string | null };

const SEMVER = /^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$/i;

function parseVersion(value: string): ParsedVersion | null {
  const match = SEMVER.exec(value.trim());
  if (!match) return null;
  return {
    core: [Number(match[1]), Number(match[2]), Number(match[3])],
    prerelease: match[4] ?? null,
  };
}

/** Versão sem o `v` e sem metadados de build, para exibir. */
function displayVersion(value: string): string {
  return value.trim().replace(/^v/i, '').replace(/\+.*$/, '');
}

/**
 * Compara duas versões semver (com ou sem `v`), numericamente. Um
 * pré-lançamento fica abaixo da versão final. Devolve null se alguma não for
 * semver.
 */
export function compareVersions(a: string, b: string): -1 | 0 | 1 | null {
  const left = parseVersion(a);
  const right = parseVersion(b);
  if (!left || !right) return null;
  for (let i = 0; i < 3; i++) {
    if (left.core[i] !== right.core[i]) return left.core[i] > right.core[i] ? 1 : -1;
  }
  if (left.prerelease === right.prerelease) return 0;
  if (left.prerelease === null) return 1;
  if (right.prerelease === null) return -1;
  return left.prerelease.localeCompare(right.prerelease, 'en', { numeric: true }) > 0 ? 1 : -1;
}

/** Interpreta a resposta do endpoint `releases/latest` contra a versão atual. */
export function evaluateRelease(current: string, payload: unknown): UpdateCheckResult {
  const tag = (payload as { tag_name?: unknown } | null)?.tag_name;
  if (typeof tag !== 'string') return { kind: 'error', reason: 'invalid' };
  const order = compareVersions(tag, current);
  if (order === null) return { kind: 'error', reason: 'invalid' };
  if (order > 0) return { kind: 'available', version: displayVersion(tag), tag };
  return { kind: 'upToDate', latest: displayVersion(tag) };
}

type FetchFn = (url: string, init: RequestInit) => Promise<Response>;

/**
 * Consulta a última release. Não envia nada além do necessário: sem cookies,
 * sem referrer, sem identificadores; o User-Agent da webview é só
 * `Inspectre/<versão>`.
 * Nunca lança: falhas viram `{ kind: 'error' }`.
 */
export async function checkLatestRelease(
  current: string,
  fetchFn: FetchFn = (url, init) => fetch(url, init),
): Promise<UpdateCheckResult> {
  let response: Response;
  try {
    response = await fetchFn(LATEST_RELEASE_URL, {
      method: 'GET',
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      cache: 'no-store',
      // Só o Accept. O User-Agent é o da webview, `Inspectre/<versão>` (tauri.conf.json):
      // o fetch do Chromium ignora esse cabeçalho, e no WebKit ele forçaria um preflight.
      headers: { Accept: 'application/vnd.github+json' },
    });
  } catch {
    return { kind: 'error', reason: 'offline' };
  }
  if (response.status === 403 || response.status === 429) {
    return { kind: 'error', reason: 'rateLimited' };
  }
  if (!response.ok) return { kind: 'error', reason: 'unavailable' };
  let payload: unknown;
  try {
    payload = await response.json();
  } catch {
    return { kind: 'error', reason: 'invalid' };
  }
  return evaluateRelease(current, payload);
}

/**
 * A checagem automática roda se estiver ligada e a última foi há 24 h ou mais
 * (ou nunca houve). Um horário salvo no futuro (relógio ajustado) não trava a
 * checagem.
 */
export function shouldCheckNow(input: {
  enabled: boolean;
  lastCheckedAt: number | null;
  now: number;
  intervalMs?: number;
}): boolean {
  const { enabled, lastCheckedAt, now, intervalMs = CHECK_INTERVAL_MS } = input;
  if (!enabled) return false;
  if (lastCheckedAt === null || lastCheckedAt > now) return true;
  return now - lastCheckedAt >= intervalMs;
}
