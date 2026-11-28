import type { BenchHistoryEntry } from '@/shared/generated/BenchHistoryEntry';
import type { CpuInfo } from '@/shared/generated/CpuInfo';
import type { GraphicsInfo } from '@/shared/generated/GraphicsInfo';
import type { MainboardInfo } from '@/shared/generated/MainboardInfo';
import type { MemoryInfo } from '@/shared/generated/MemoryInfo';
import type { OsInfo } from '@/shared/generated/OsInfo';

import { redactIdentifiers } from './redact';

/** Identificador do formato. Documentado em `docs/relatorio-json.md`. */
export const REPORT_FORMAT = 'inspectre-report';

/**
 * Versão do formato JSON. Sobe quando um campo muda de sentido ou sai;
 * campos novos não sobem a versão (leitores devem ignorar o que não
 * conhecem).
 */
export const REPORT_FORMAT_VERSION = 1;

export type ReportSectionId = 'os' | 'cpu' | 'mainboard' | 'memory' | 'graphics' | 'bench';

export type ReportData = {
  os: OsInfo | null;
  cpu: CpuInfo | null;
  mainboard: MainboardInfo | null;
  memory: MemoryInfo | null;
  graphics: GraphicsInfo | null;
  /** Execução mais recente do histórico do bench, se houver. */
  bench: BenchHistoryEntry | null;
};

export type ReportError = { section: ReportSectionId; code: string };

export type InspectreReport = ReportData & {
  format: typeof REPORT_FORMAT;
  formatVersion: typeof REPORT_FORMAT_VERSION;
  /** ISO 8601 em UTC. */
  generatedAt: string;
  generator: { name: 'Inspectre'; version: string };
  /** Idioma em que o TXT/HTML foi gerado. Não muda o conteúdo do JSON. */
  locale: string;
  privacy: {
    identifiersIncluded: boolean;
    /** Caminhos dos campos que tinham valor e foram trocados por `null`. */
    redactedFields: string[];
  };
  errors: ReportError[];
};

export type BuildReportInput = {
  data: ReportData;
  errors: ReportError[];
  appVersion: string;
  locale: string;
  includeIdentifiers: boolean;
  now: Date;
};

export function buildReport(input: BuildReportInput): InspectreReport {
  const { value, redactedFields } = input.includeIdentifiers
    ? { value: input.data, redactedFields: [] }
    : redactIdentifiers(input.data);
  return {
    format: REPORT_FORMAT,
    formatVersion: REPORT_FORMAT_VERSION,
    generatedAt: input.now.toISOString(),
    generator: { name: 'Inspectre', version: input.appVersion },
    locale: input.locale,
    privacy: { identifiersIncluded: input.includeIdentifiers, redactedFields },
    ...value,
    errors: input.errors,
  };
}
