import { WORKLOADS, type BenchSummary, type ThroughputPair, type WorkloadKey } from './compare';

/**
 * Tabela de CPUs de referência versionada em `data/bench-reference.json`.
 * O formato está documentado em `docs/bench-referencia.md`.
 */
export const REFERENCE_SCHEMA_VERSION = 1;

/** Contribuições apontam para a issue ou o PR deste repositório que trouxe o JSON. */
const CONTRIBUTION_URL =
  /^https:\/\/github\.com\/oGabrielSilva\/inspectre\/(issues|pull)\/\d+(#.*)?$/;
/** Medições do mantenedor apontam para o PR ou o commit que adicionou a entrada. */
const MAINTAINER_URL =
  /^https:\/\/github\.com\/oGabrielSilva\/inspectre\/(pull\/\d+|commit\/[0-9a-f]{7,40})(#.*)?$/;
const DATE = /^\d{4}-\d{2}-\d{2}$/;
const VERSION = /^\d+\.\d+\.\d+$/;
const ID = /^[a-z0-9]+(-[a-z0-9]+)*$/;

export type ReferenceSource = {
  /** `maintainer`: medido pelo mantenedor; `contribution`: enviado por issue/PR. */
  kind: 'maintainer' | 'contribution';
  contributor?: string;
  /** Issue/PR (contribuição) ou PR/commit (mantenedor) deste repositório. */
  url: string;
  /** Data da medição, `AAAA-MM-DD`. */
  measuredAt: string;
};

export type ReferenceEntry = {
  id: string;
  cpu: string;
  cores: number;
  threads: number;
  os: string;
  appVersion: string;
  benchVersion: number;
  durationSecs: number;
  results: Record<WorkloadKey, ThroughputPair>;
  source: ReferenceSource;
  notes?: string;
};

export type ReferenceTable = {
  schemaVersion: typeof REFERENCE_SCHEMA_VERSION;
  entries: ReferenceEntry[];
};

const isObject = (v: unknown): v is Record<string, unknown> =>
  v !== null && typeof v === 'object' && !Array.isArray(v);
const isText = (v: unknown): v is string => typeof v === 'string' && v.trim().length > 0;
const isPositiveInt = (v: unknown): v is number => Number.isInteger(v) && (v as number) > 0;
const isThroughput = (v: unknown): v is number =>
  typeof v === 'number' && Number.isFinite(v) && v > 0;

function validateEntry(entry: unknown, at: string): string[] {
  if (!isObject(entry)) return [`${at}: precisa ser um objeto`];
  const errors: string[] = [];
  const need = (ok: boolean, field: string, rule: string) => {
    if (!ok) errors.push(`${at}.${field}: ${rule}`);
  };

  need(typeof entry.id === 'string' && ID.test(entry.id), 'id', 'kebab-case, só [a-z0-9-]');
  need(isText(entry.cpu), 'cpu', 'nome do processador como o Inspectre mostra');
  need(isPositiveInt(entry.cores), 'cores', 'inteiro positivo');
  need(isPositiveInt(entry.threads), 'threads', 'inteiro positivo');
  if (isPositiveInt(entry.cores) && isPositiveInt(entry.threads)) {
    need(entry.threads >= entry.cores, 'threads', 'não pode ser menor que cores');
  }
  need(isText(entry.os), 'os', 'sistema operacional e versão');
  need(
    typeof entry.appVersion === 'string' && VERSION.test(entry.appVersion),
    'appVersion',
    'X.Y.Z',
  );
  need(isPositiveInt(entry.benchVersion), 'benchVersion', 'inteiro positivo');
  need(
    isPositiveInt(entry.durationSecs) && (entry.durationSecs as number) <= 30,
    'durationSecs',
    'inteiro de 1 a 30',
  );
  if (entry.notes !== undefined) need(typeof entry.notes === 'string', 'notes', 'texto');

  if (!isObject(entry.results)) {
    errors.push(`${at}.results: precisa ser um objeto`);
  } else {
    for (const key of WORKLOADS) {
      const pair = entry.results[key];
      if (!isObject(pair)) {
        errors.push(`${at}.results.${key}: carga ausente`);
        continue;
      }
      need(isThroughput(pair.single), `results.${key}.single`, 'vazão positiva');
      need(isThroughput(pair.multi), `results.${key}.multi`, 'vazão positiva');
    }
  }

  const source = entry.source;
  if (!isObject(source)) {
    errors.push(`${at}.source: origem da medição obrigatória`);
  } else {
    need(
      source.kind === 'maintainer' || source.kind === 'contribution',
      'source.kind',
      '"maintainer" ou "contribution"',
    );
    need(
      typeof source.measuredAt === 'string' &&
        DATE.test(source.measuredAt) &&
        !Number.isNaN(Date.parse(source.measuredAt)),
      'source.measuredAt',
      'data AAAA-MM-DD',
    );
    if (source.kind === 'contribution') {
      need(isText(source.contributor), 'source.contributor', 'usuário do GitHub');
      need(
        typeof source.url === 'string' && CONTRIBUTION_URL.test(source.url),
        'source.url',
        'link da issue ou PR deste repositório',
      );
    } else if (source.kind === 'maintainer') {
      need(
        typeof source.url === 'string' && MAINTAINER_URL.test(source.url),
        'source.url',
        'link do PR ou commit deste repositório que adicionou a medição',
      );
    }
  }
  return errors;
}

/** Lista os problemas da tabela; vazia quando ela é válida. */
export function validateReferenceTable(input: unknown): string[] {
  if (!isObject(input)) return ['a tabela precisa ser um objeto'];
  const errors: string[] = [];
  if (input.schemaVersion !== REFERENCE_SCHEMA_VERSION) {
    errors.push(`schemaVersion: esperado ${REFERENCE_SCHEMA_VERSION}`);
  }
  if (!Array.isArray(input.entries)) {
    errors.push('entries: precisa ser uma lista');
    return errors;
  }
  const seen = new Set<string>();
  input.entries.forEach((entry, index) => {
    const at = `entries[${index}]`;
    errors.push(...validateEntry(entry, at));
    if (isObject(entry) && typeof entry.id === 'string') {
      if (seen.has(entry.id)) errors.push(`${at}.id: repetido (${entry.id})`);
      seen.add(entry.id);
    }
  });
  return errors;
}

export function referenceSummary(entry: ReferenceEntry): BenchSummary {
  return { benchVersion: entry.benchVersion, results: entry.results };
}

/** Quantas execuções o histórico local guarda (`MAX_ENTRIES` no Rust). */
export const HISTORY_MAX_ENTRIES = 100;
