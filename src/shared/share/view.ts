// Leitura de um relatório compartilhado: abrir o link e montar a versão
// legível. Serve ao app (prévia e comparação com um link) e à página `/r/`
// da landing page, que importa este módulo.
//
// Tudo aqui é texto puro para o template; nada vira HTML, então conteúdo
// malicioso num link aparece como texto e não executa.

import { WORKLOADS } from '@/shared/bench/compare';
import { formatBytes, formatCacheSize, formatMhz, formatThroughput } from '@/shared/format';
import type { ReportSectionId } from '@/shared/report/build';

import {
  decodeReportPayload,
  extractPayload,
  ShareLinkError,
  type ShareLinkErrorCode,
} from './codec';
import { parseSharedReport, SHARE_SECTIONS, SharedReportError, type SharedView } from './share';

export type Translate = (key: string, params?: Record<string, unknown>) => string;

export type ViewRow = { key: string; value: string };
export type ViewGroup = { title: string | null; rows: ViewRow[] };
export type ViewSection = { section: ReportSectionId; groups: ViewGroup[] };

export type OpenResult =
  { ok: true; report: SharedView } | { ok: false; code: ShareLinkErrorCode | 'invalid' };

/** Unidade de cada carga do bench (a mesma da comparação da aba Bench). */
export const BENCH_UNITS: Record<string, string> = {
  sha256: 'B/s',
  aes256: 'B/s',
  prime: 'numbers/s',
};

/** Abre um link (ou só o fragmento) sem lançar exceção. */
export async function openReportLink(input: string): Promise<OpenResult> {
  try {
    const json = await decodeReportPayload(extractPayload(input));
    return { ok: true, report: parseSharedReport(json) };
  } catch (error) {
    if (error instanceof ShareLinkError) return { ok: false, code: error.code };
    if (error instanceof SharedReportError) return { ok: false, code: 'invalid' };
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
const mts = (value: number | null) => (value === null ? null : `${value} MT/s`);

export function describeReport(report: SharedView, t: Translate): ViewSection[] {
  const out: ViewSection[] = [];
  for (const section of SHARE_SECTIONS) {
    const groups = describeSection(report, section, t);
    if (groups) out.push({ section, groups });
  }
  return out;
}

function describeSection(
  report: SharedView,
  section: ReportSectionId,
  t: Translate,
): ViewGroup[] | null {
  switch (section) {
    case 'os': {
      const o = report.os;
      if (!o) return null;
      return [
        {
          title: null,
          rows: rows([
            ['osName', o.longVersion ?? o.name],
            ['kernel', o.kernelVersion],
            ['arch', o.arch],
            ['hostname', o.hostname],
          ]),
        },
      ];
    }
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
            ['biosVendor', b.biosVendor],
            ['biosVersion', b.biosVersion],
            ['biosDate', b.biosDate],
            ['firmware', t(`share.values.firmware.${b.firmwareType}`)],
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
            ['speed', mts(mod.speedMhz)],
            ['configuredSpeed', mts(mod.configuredSpeedMhz)],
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
      return [
        {
          title: null,
          rows: rows([
            ['benchCpu', b.cpuName],
            ['benchDate', b.recordedOn],
            ['benchVersion', String(b.summary.benchVersion)],
            ['threads', String(b.threads)],
          ]),
        },
        ...WORKLOADS.map((key) => ({
          title: t(`bench.workloads.${key}`),
          rows: rows([
            ['singleThread', formatThroughput(b.summary.results[key].single, BENCH_UNITS[key]!)],
            ['multiThread', formatThroughput(b.summary.results[key].multi, BENCH_UNITS[key]!)],
          ]),
        })),
      ];
    }
  }
}
