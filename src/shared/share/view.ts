// Leitura de um relatório compartilhado: abrir o link, montar a versão
// legível e comparar o bench. Serve ao app (prévia e "comparar com um link")
// e à página `/r/` da landing page, que importa este módulo.
//
// Tudo aqui é texto puro para o template; nada vira HTML, então conteúdo
// malicioso num link aparece como texto e não executa.

import { formatBytes, formatCacheSize, formatMhz, formatThroughput } from '@/shared/format';

import { decodeReportPayload, extractPayload, ShareLinkError } from './codec';
import { parseReport, REPORT_SECTIONS, ReportFormatError, type ReportSection } from './report';
import type { BenchWorkloadId, SharedBench, SharedReport } from './schema';

export type Translate = (key: string, params?: Record<string, unknown>) => string;

export type ViewRow = { key: string; value: string };
export type ViewGroup = { title: string | null; rows: ViewRow[] };
export type ViewSection = { section: ReportSection; groups: ViewGroup[] };

export type OpenResult =
  | { ok: true; report: SharedReport }
  | { ok: false; code: 'format' | 'version' | 'corrupt' | 'too-large' | 'invalid' };

/** Abre um link (ou só o fragmento) sem lançar exceção. */
export async function openReportLink(input: string): Promise<OpenResult> {
  try {
    const json = await decodeReportPayload(extractPayload(input));
    return { ok: true, report: parseReport(json) };
  } catch (error) {
    if (error instanceof ShareLinkError) return { ok: false, code: error.code };
    if (error instanceof ReportFormatError) return { ok: false, code: 'invalid' };
    throw error;
  }
}

function rows(entries: Array<[string, string | null | undefined]>): ViewRow[] {
  return entries
    .filter((entry): entry is [string, string] => entry[1] != null && entry[1] !== '')
    .map(([key, value]) => ({ key: `share.fields.${key}`, value }));
}

const yesNo = (t: Translate, value: boolean | null) =>
  value === null ? null : t(value ? 'share.values.yes' : 'share.values.no');
const mhz = (value: number | null) => (value === null ? null : formatMhz(value));
const cache = (kb: number | null) => (kb === null ? null : formatCacheSize(kb));

export function describeReport(report: SharedReport, t: Translate): ViewSection[] {
  const out: ViewSection[] = [];
  for (const section of REPORT_SECTIONS) {
    const groups = describeSection(report, section, t);
    if (groups) out.push({ section, groups });
  }
  return out;
}

function describeSection(
  report: SharedReport,
  section: ReportSection,
  t: Translate,
): ViewGroup[] | null {
  switch (section) {
    case 'cpu': {
      const c = report.cpu;
      if (!c) return null;
      return [
        {
          title: null,
          rows: rows([
            ['name', c.name],
            ['vendor', c.vendor],
            ['codename', c.codename],
            ['socket', c.socket],
            ['familyModelStepping', `${c.family} / ${c.model} / ${c.stepping}`],
            ['coresThreads', `${c.cores} / ${c.threads}`],
            ['baseClock', mhz(c.baseClockMhz)],
            ['maxClock', mhz(c.maxClockMhz)],
            ['l1d', cache(c.cacheKb.l1d)],
            ['l1i', cache(c.cacheKb.l1i)],
            ['l2', cache(c.cacheKb.l2)],
            ['l3', cache(c.cacheKb.l3)],
            ['instructionSets', c.instructionSets.join(', ')],
          ]),
        },
      ];
    }
    case 'mainboard': {
      const b = report.mainboard;
      if (!b) return null;
      return [
        {
          title: null,
          rows: rows([
            ['manufacturer', b.manufacturer],
            ['product', b.product],
            ['version', b.version],
            ['serial', b.serial],
            ['biosVendor', b.bios.vendor],
            ['biosVersion', b.bios.version],
            ['biosDate', b.bios.releaseDate],
            ['firmware', t(`share.values.firmware.${b.bios.firmwareType}`)],
            ['secureBoot', yesNo(t, b.secureBoot)],
            ['tpm', b.tpmSpecVersion],
          ]),
        },
      ];
    }
    case 'memory': {
      const m = report.memory;
      if (!m) return null;
      return [
        {
          title: null,
          rows: rows([
            ['total', formatBytes(m.totalBytes)],
            ['slots', `${m.slotsPopulated} / ${m.slotsTotal}`],
            ['channels', t(`share.values.channels.${m.channels}`)],
            ['ecc', yesNo(t, m.ecc)],
          ]),
        },
        ...m.modules.map((mod) => ({
          title: mod.slot,
          rows: rows([
            ['size', formatBytes(mod.sizeBytes)],
            ['type', mod.memoryType],
            ['speed', mod.speedMhz === null ? null : `${mod.speedMhz} MT/s`],
            [
              'configuredSpeed',
              mod.configuredSpeedMhz === null ? null : `${mod.configuredSpeedMhz} MT/s`,
            ],
            ['manufacturer', mod.manufacturer],
            ['partNumber', mod.partNumber],
            ['serial', mod.serial],
          ]),
        })),
      ];
    }
    case 'graphics': {
      const g = report.graphics;
      if (!g) return null;
      return g.adapters.map((a) => ({
        title: a.name,
        rows: rows([
          ['gpuVendor', t(`share.values.gpuVendor.${a.vendor}`)],
          ['gpuKind', t(`share.values.gpuKind.${a.kind}`)],
          ['dedicatedMemory', formatBytes(a.dedicatedMemoryBytes)],
          ['driver', a.driverVersion],
        ]),
      }));
    }
    case 'bench': {
      const b = report.bench;
      if (!b) return null;
      return b.workloads.map((w) => ({
        title: t(`bench.workloads.${w.id}`),
        rows: rows([
          ['singleThread', formatThroughput(w.singleThread, w.unit)],
          ['multiThread', formatThroughput(w.multiThread, w.unit)],
          ['threads', String(w.threads)],
          ['scaling', `${w.scaling.toFixed(2)}x`],
        ]),
      }));
    }
  }
}

export type BenchComparisonRow = {
  id: BenchWorkloadId;
  mode: 'singleThread' | 'multiThread';
  unit: string;
  mine: number;
  other: number;
  /** mine / other; `null` quando o outro valor é zero. */
  ratio: number | null;
};

/** Compara carga a carga; ignora o que não tem par com a mesma unidade. */
export function compareBench(mine: SharedBench, other: SharedBench): BenchComparisonRow[] {
  if (mine.benchVersion !== other.benchVersion) return [];
  const out: BenchComparisonRow[] = [];
  for (const w of mine.workloads) {
    const o = other.workloads.find((x) => x.id === w.id);
    if (!o || o.unit !== w.unit) continue;
    for (const mode of ['singleThread', 'multiThread'] as const) {
      out.push({
        id: w.id,
        mode,
        unit: w.unit,
        mine: w[mode],
        other: o[mode],
        ratio: o[mode] > 0 ? w[mode] / o[mode] : null,
      });
    }
  }
  return out;
}

/** Diferença relativa com sinal: 1.23 vira "+23%". */
export function formatRatio(ratio: number | null): string {
  if (ratio === null) return '';
  const percent = Math.round((ratio - 1) * 100);
  if (percent === 0) return '0%';
  return `${percent > 0 ? '+' : ''}${percent}%`;
}
