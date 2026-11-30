/** Preferências e memória da checagem de atualização, por máquina. */

export const UPDATE_PREFS_STORAGE_KEY = 'inspectre.updateCheck';

export type UpdatePrefs = {
  /** Checagem automática ao abrir, no máximo uma vez por dia. */
  auto: boolean;
  /** Horário (ms desde a época) da última checagem que obteve resposta. */
  lastCheckedAt: number | null;
  /** Última versão publicada vista, para manter o aviso entre aberturas. */
  latest: { version: string; tag: string } | null;
};

export const DEFAULT_UPDATE_PREFS: UpdatePrefs = Object.freeze({
  auto: true,
  lastCheckedAt: null,
  latest: null,
}) as UpdatePrefs;

type PrefsStorage = Pick<Storage, 'getItem' | 'setItem'>;

function defaultStorage(): PrefsStorage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

function isLatest(value: unknown): value is UpdatePrefs['latest'] {
  if (value === null) return true;
  const candidate = value as { version?: unknown; tag?: unknown } | undefined;
  return typeof candidate?.version === 'string' && typeof candidate.tag === 'string';
}

export function readUpdatePrefs(storage = defaultStorage()): UpdatePrefs {
  try {
    const raw = storage?.getItem(UPDATE_PREFS_STORAGE_KEY);
    if (!raw) return { ...DEFAULT_UPDATE_PREFS };
    const parsed = JSON.parse(raw) as Partial<Record<keyof UpdatePrefs, unknown>>;
    const valid =
      typeof parsed.auto === 'boolean' &&
      (parsed.lastCheckedAt === null || Number.isFinite(parsed.lastCheckedAt)) &&
      isLatest(parsed.latest);
    return valid ? (parsed as UpdatePrefs) : { ...DEFAULT_UPDATE_PREFS };
  } catch {
    return { ...DEFAULT_UPDATE_PREFS };
  }
}

/** Se o armazenamento falhar, a preferência vale só para esta sessão. */
export function writeUpdatePrefs(prefs: UpdatePrefs, storage = defaultStorage()): void {
  try {
    storage?.setItem(UPDATE_PREFS_STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    // Sem armazenamento, nada a fazer.
  }
}
