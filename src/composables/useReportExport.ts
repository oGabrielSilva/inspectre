import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { ref } from 'vue';

import { normalizeError } from '@/shared/errors';
import type { BenchHistoryEntry } from '@/shared/generated/BenchHistoryEntry';
import {
  buildReport,
  type ReportData,
  type ReportError,
  type ReportSectionId,
} from '@/shared/report/build';
import { renderReport, type ReportFormat } from '@/shared/report/render';
import type { Translate } from '@/shared/report/sections';
import { logger } from '@/utils/logger';

export type ExportOptions = {
  format: ReportFormat;
  includeIdentifiers: boolean;
  locale: string;
  t: Translate;
};

export type ExportResult = {
  /** Caminho salvo, ou `null` se o usuário cancelou o diálogo. */
  path: string | null;
  /** Seções que não puderam ser lidas e ficaram de fora. */
  errors: ReportError[];
};

const PROBES: Array<[Exclude<ReportSectionId, 'bench'>, string]> = [
  ['os', 'os_info'],
  ['cpu', 'cpu_info'],
  ['mainboard', 'mainboard_info'],
  ['memory', 'memory_info'],
  ['graphics', 'graphics_info'],
];

const exporting = ref(false);

/** Lê todas as seções locais; usado pela exportação e pelo link compartilhável. */
export async function collectReportData(): Promise<{ data: ReportData; errors: ReportError[] }> {
  const errors: ReportError[] = [];
  const read = async <T>(section: ReportSectionId, command: string): Promise<T | null> => {
    try {
      return await invoke<T>(command);
    } catch (err) {
      errors.push({ section, code: normalizeError(err).code });
      logger.warn('relatório: seção falhou', section, err);
      return null;
    }
  };

  const [probes, history] = await Promise.all([
    Promise.all(PROBES.map(([section, command]) => read(section, command))),
    read<BenchHistoryEntry[]>('bench', 'bench_history'),
  ]);
  const [os, cpu, mainboard, memory, graphics] = probes as [
    ReportData['os'],
    ReportData['cpu'],
    ReportData['mainboard'],
    ReportData['memory'],
    ReportData['graphics'],
  ];
  // Mantém a ordem das seções no relatório, não a ordem em que falharam.
  const order: ReportSectionId[] = ['os', 'cpu', 'mainboard', 'memory', 'graphics', 'bench'];
  errors.sort((a, b) => order.indexOf(a.section) - order.indexOf(b.section));
  return {
    data: { os, cpu, mainboard, memory, graphics, bench: history?.[0] ?? null },
    errors,
  };
}

async function exportReport(options: ExportOptions): Promise<ExportResult> {
  if (exporting.value) return { path: null, errors: [] };
  exporting.value = true;
  try {
    const [{ data, errors }, appVersion] = await Promise.all([collectReportData(), getVersion()]);
    const report = buildReport({
      data,
      errors,
      appVersion,
      locale: options.locale,
      includeIdentifiers: options.includeIdentifiers,
      now: new Date(),
    });
    const contents = renderReport(report, options.format, options.t);
    const path = await invoke<string | null>('save_report', {
      format: options.format,
      contents,
      fileStem: options.t('report.export.fileStem'),
      filterName: options.t(`report.export.formats.${options.format}`),
    });
    return { path, errors };
  } finally {
    exporting.value = false;
  }
}

export function useReportExport() {
  return { exporting, exportReport };
}
