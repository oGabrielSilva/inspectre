// O conteúdo do link compartilhável é o mesmo relatório `inspectre-report`
// da exportação (docs/relatorio-json.md): mesma montagem, mesma ocultação de
// seriais e identificadores. Este módulo só acrescenta a escolha de seções e
// a leitura segura de um relatório vindo de um link.
//
// `parseSharedReport` roda em quem abre um link: o conteúdo é de terceiros,
// então só os campos que a visualização mostra são lidos, cada um conferido,
// e o resto é descartado.

import { WORKLOADS, type BenchSummary, type WorkloadKey } from '@/shared/bench/compare';
import {
  buildReport,
  REPORT_FORMAT,
  REPORT_FORMAT_VERSION,
  type InspectreReport,
  type ReportData,
  type ReportError,
  type ReportSectionId,
} from '@/shared/report/build';
import type { ChannelConfig } from '@/shared/generated/ChannelConfig';
import type { FirmwareType } from '@/shared/generated/FirmwareType';
import type { GpuKind } from '@/shared/generated/GpuKind';
import type { GpuVendor } from '@/shared/generated/GpuVendor';

export const SHARE_SECTIONS: readonly ReportSectionId[] = [
  'os',
  'cpu',
  'mainboard',
  'memory',
  'graphics',
  'bench',
];

export type ShareOptions = {
  sections: Record<ReportSectionId, boolean>;
  /** Desligado por padrão: seriais, nome da máquina e demais identificadores. */
  includeIdentifiers: boolean;
};

export type ShareInput = {
  data: ReportData;
  errors: ReportError[];
  appVersion: string;
  locale: string;
  now: Date;
};

export function defaultShareOptions(): ShareOptions {
  return {
    sections: Object.fromEntries(SHARE_SECTIONS.map((s) => [s, true])) as Record<
      ReportSectionId,
      boolean
    >,
    includeIdentifiers: false,
  };
}

export function buildShareReport(input: ShareInput, options: ShareOptions): InspectreReport {
  const data = Object.fromEntries(
    SHARE_SECTIONS.map((s) => [s, options.sections[s] ? input.data[s] : null]),
  ) as ReportData;
  return buildReport({
    data,
    errors: input.errors.filter((e) => options.sections[e.section]),
    appVersion: input.appVersion,
    locale: input.locale,
    includeIdentifiers: options.includeIdentifiers,
    now: input.now,
  });
}

/** O texto exato que a prévia mostra e que vai, comprimido, no link. */
export function serializeReport(report: InspectreReport): string {
  return JSON.stringify(report, null, 2);
}

// ---------------------------------------------------------------------------
// Modelo de leitura: só o que a visualização mostra.

export type SharedView = {
  appVersion: string;
  /** Data (AAAA-MM-DD) de `generatedAt`. */
  generatedOn: string;
  identifiersIncluded: boolean;
  os: {
    name: string | null;
    longVersion: string | null;
    kernelVersion: string | null;
    arch: string;
    hostname: string | null;
  } | null;
  cpu: {
    name: string;
    vendor: string;
    codename: string | null;
    socket: string | null;
    cores: number;
    threads: number;
    baseClockMhz: number | null;
    maxClockMhz: number | null;
    cacheKb: { l1d: number | null; l1i: number | null; l2: number | null; l3: number | null };
    instructionSets: string[];
  } | null;
  mainboard: {
    manufacturer: string | null;
    product: string | null;
    version: string | null;
    serial: string | null;
    biosVendor: string | null;
    biosVersion: string | null;
    biosDate: string | null;
    firmwareType: FirmwareType;
    secureBoot: boolean | null;
    tpmSpecVersion: string | null;
  } | null;
  memory: {
    totalBytes: number;
    slotsTotal: number;
    slotsPopulated: number;
    channels: ChannelConfig;
    ecc: boolean;
    modules: Array<{
      slot: string;
      sizeBytes: number;
      memoryType: string | null;
      speedMhz: number | null;
      configuredSpeedMhz: number | null;
      manufacturer: string | null;
      partNumber: string | null;
      serial: string | null;
    }>;
  } | null;
  graphics: {
    adapters: Array<{
      name: string;
      vendor: GpuVendor;
      kind: GpuKind;
      dedicatedMemoryBytes: number;
      driverVersion: string | null;
    }>;
  } | null;
  bench: {
    cpuName: string;
    recordedOn: string;
    threads: number;
    summary: BenchSummary;
  } | null;
};

export class SharedReportError extends Error {
  readonly path: string;

  constructor(path: string) {
    super(`campo inválido: ${path}`);
    this.name = 'SharedReportError';
    this.path = path;
  }
}

const MAX_TEXT = 256;
const MAX_LIST = 64;
const MAX_INSTRUCTION_SETS = 256;

type Obj = Record<string, unknown>;

function obj(value: unknown, path: string): Obj {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new SharedReportError(path);
  }
  return value as Obj;
}

function text(value: unknown, path: string): string {
  if (typeof value !== 'string' || value.length > MAX_TEXT) throw new SharedReportError(path);
  return value;
}

function optText(value: unknown, path: string): string | null {
  return value === null || value === undefined ? null : text(value, path);
}

// Tetos generosos: valores reais ficam muito abaixo, e números absurdos num
// link são recusados em vez de quebrar a formatação.
const LIMIT = {
  count: 4096,
  mhz: 100_000,
  kb: 1 << 30,
  bytes: Number.MAX_SAFE_INTEGER,
  throughput: 1e15,
  version: 1000,
} as const;

function num(value: unknown, path: string, max: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0 || value > max) {
    throw new SharedReportError(path);
  }
  return value;
}

function int(value: unknown, path: string, max: number): number {
  const n = num(value, path, max);
  if (!Number.isInteger(n)) throw new SharedReportError(path);
  return n;
}

function optNum(value: unknown, path: string, max: number): number | null {
  return value === null || value === undefined ? null : num(value, path, max);
}

function bool(value: unknown, path: string): boolean {
  if (typeof value !== 'boolean') throw new SharedReportError(path);
  return value;
}

function optBool(value: unknown, path: string): boolean | null {
  return value === null || value === undefined ? null : bool(value, path);
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[], path: string): T {
  if (typeof value !== 'string' || !allowed.includes(value as T)) {
    throw new SharedReportError(path);
  }
  return value as T;
}

function list<T>(value: unknown, path: string, max: number, item: (v: unknown, p: string) => T) {
  if (!Array.isArray(value) || value.length > max) throw new SharedReportError(path);
  return value.map((v, i) => item(v, `${path}[${i}]`));
}

function section<T>(value: unknown, path: string, parse: (o: Obj, p: string) => T): T | null {
  return value === null || value === undefined ? null : parse(obj(value, path), path);
}

function isoDate(value: unknown, path: string): string {
  const raw = text(value, path);
  if (!/^\d{4}-\d{2}-\d{2}T/.test(raw)) throw new SharedReportError(path);
  return raw.slice(0, 10);
}

/** Valida o JSON de um link e devolve só os campos que a visualização usa. */
export function parseSharedReport(json: string): SharedView {
  let raw: unknown;
  try {
    raw = JSON.parse(json);
  } catch {
    throw new SharedReportError('$');
  }
  const root = obj(raw, '$');
  if (root.format !== REPORT_FORMAT) throw new SharedReportError('format');
  if (root.formatVersion !== REPORT_FORMAT_VERSION) throw new SharedReportError('formatVersion');
  const generator = obj(root.generator, 'generator');
  const privacy = obj(root.privacy, 'privacy');

  return {
    appVersion: text(generator.version, 'generator.version'),
    generatedOn: isoDate(root.generatedAt, 'generatedAt'),
    identifiersIncluded: bool(privacy.identifiersIncluded, 'privacy.identifiersIncluded'),
    os: section(root.os, 'os', (o, p) => ({
      name: optText(o.name, `${p}.name`),
      longVersion: optText(o.longVersion, `${p}.longVersion`),
      kernelVersion: optText(o.kernelVersion, `${p}.kernelVersion`),
      arch: text(o.arch, `${p}.arch`),
      hostname: optText(o.hostname, `${p}.hostname`),
    })),
    cpu: section(root.cpu, 'cpu', parseCpu),
    mainboard: section(root.mainboard, 'mainboard', parseMainboard),
    memory: section(root.memory, 'memory', parseMemory),
    graphics: section(root.graphics, 'graphics', parseGraphics),
    bench: optionalBench(root.bench),
  };
}

function cacheSize(cache: Obj, key: string, p: string): number | null {
  const level = cache[key];
  if (level === null || level === undefined) return null;
  return int(obj(level, `${p}.${key}`).sizeKb, `${p}.${key}.sizeKb`, LIMIT.kb);
}

function parseCpu(o: Obj, p: string): NonNullable<SharedView['cpu']> {
  const cache = obj(o.cache, `${p}.cache`);
  return {
    name: text(o.name, `${p}.name`),
    vendor: text(o.vendor, `${p}.vendor`),
    codename: optText(o.codename, `${p}.codename`),
    socket: optText(o.socket, `${p}.socket`),
    cores: int(o.cores, `${p}.cores`, LIMIT.count),
    threads: int(o.threads, `${p}.threads`, LIMIT.count),
    baseClockMhz: optNum(o.baseClockMhz, `${p}.baseClockMhz`, LIMIT.mhz),
    maxClockMhz: optNum(o.maxClockMhz, `${p}.maxClockMhz`, LIMIT.mhz),
    cacheKb: {
      l1d: cacheSize(cache, 'l1Data', `${p}.cache`),
      l1i: cacheSize(cache, 'l1Inst', `${p}.cache`),
      l2: cacheSize(cache, 'l2', `${p}.cache`),
      l3: cacheSize(cache, 'l3', `${p}.cache`),
    },
    instructionSets: list(o.instructionSets, `${p}.instructionSets`, MAX_INSTRUCTION_SETS, text),
  };
}

function parseMainboard(o: Obj, p: string): NonNullable<SharedView['mainboard']> {
  const bios = obj(o.bios, `${p}.bios`);
  const security = obj(o.security, `${p}.security`);
  const tpmPresent = bool(security.tpmPresent, `${p}.security.tpmPresent`);
  return {
    manufacturer: optText(o.manufacturer, `${p}.manufacturer`),
    product: optText(o.product, `${p}.product`),
    version: optText(o.version, `${p}.version`),
    serial: optText(o.serial, `${p}.serial`),
    biosVendor: optText(bios.vendor, `${p}.bios.vendor`),
    biosVersion: optText(bios.version, `${p}.bios.version`),
    biosDate: optText(bios.releaseDate, `${p}.bios.releaseDate`),
    firmwareType: oneOf(bios.firmwareType, ['bios', 'uefi', 'unknown'], `${p}.bios.firmwareType`),
    secureBoot: optBool(security.secureBoot, `${p}.security.secureBoot`),
    tpmSpecVersion: tpmPresent
      ? optText(security.tpmSpecVersion, `${p}.security.tpmSpecVersion`)
      : null,
  };
}

function parseMemory(o: Obj, p: string): NonNullable<SharedView['memory']> {
  const channels = obj(o.channels, `${p}.channels`);
  return {
    totalBytes: int(o.totalBytes, `${p}.totalBytes`, LIMIT.bytes),
    slotsTotal: int(o.slotsTotal, `${p}.slotsTotal`, LIMIT.count),
    slotsPopulated: int(o.slotsPopulated, `${p}.slotsPopulated`, LIMIT.count),
    channels: oneOf(
      channels.configuration,
      ['single', 'dual', 'triple', 'quad', 'unknown'],
      `${p}.channels.configuration`,
    ),
    ecc: bool(o.eccSupported, `${p}.eccSupported`),
    modules: list(o.modules, `${p}.modules`, MAX_LIST, (v, mp) => {
      const m = obj(v, mp);
      return {
        slot: text(m.slot, `${mp}.slot`),
        sizeBytes: int(m.sizeBytes, `${mp}.sizeBytes`, LIMIT.bytes),
        memoryType: optText(m.memoryType, `${mp}.memoryType`),
        speedMhz: optNum(m.speedMhz, `${mp}.speedMhz`, LIMIT.mhz),
        configuredSpeedMhz: optNum(m.configuredSpeedMhz, `${mp}.configuredSpeedMhz`, LIMIT.mhz),
        manufacturer: optText(m.manufacturer, `${mp}.manufacturer`),
        partNumber: optText(m.partNumber, `${mp}.partNumber`),
        serial: optText(m.serial, `${mp}.serial`),
      };
    }),
  };
}

function parseGraphics(o: Obj, p: string): NonNullable<SharedView['graphics']> {
  return {
    adapters: list(o.adapters, `${p}.adapters`, MAX_LIST, (v, ap) => {
      const a = obj(v, ap);
      return {
        name: text(a.name, `${ap}.name`),
        vendor: oneOf(
          a.vendor,
          ['nvidia', 'amd', 'intel', 'microsoft', 'qualcomm', 'other'],
          `${ap}.vendor`,
        ),
        kind: oneOf(a.kind, ['dedicated', 'integrated', 'software', 'unknown'], `${ap}.kind`),
        dedicatedMemoryBytes: int(
          a.dedicatedMemoryBytes,
          `${ap}.dedicatedMemoryBytes`,
          LIMIT.bytes,
        ),
        driverVersion: optText(a.driverVersion, `${ap}.driverVersion`),
      };
    }),
  };
}

/**
 * O bench é opcional: um bench de versão futura (cargas novas) ou malformado
 * só some da visualização, e o resto do relatório abre normalmente.
 */
function optionalBench(value: unknown): SharedView['bench'] {
  try {
    return section(value, 'bench', parseBench);
  } catch (error) {
    if (error instanceof SharedReportError) return null;
    throw error;
  }
}

function parseBench(o: Obj, p: string): NonNullable<SharedView['bench']> {
  const report = obj(o.report, `${p}.report`);
  let threads = 0;
  const results = {} as BenchSummary['results'];
  for (const key of WORKLOADS as readonly WorkloadKey[]) {
    const r = obj(report[key], `${p}.report.${key}`);
    const single = obj(r.singleThread, `${p}.report.${key}.singleThread`);
    const multi = obj(r.multiThread, `${p}.report.${key}.multiThread`);
    results[key] = {
      single: num(
        single.throughput,
        `${p}.report.${key}.singleThread.throughput`,
        LIMIT.throughput,
      ),
      multi: num(multi.throughput, `${p}.report.${key}.multiThread.throughput`, LIMIT.throughput),
    };
    threads = Math.max(
      threads,
      int(multi.threadCount, `${p}.report.${key}.multiThread.threadCount`, LIMIT.count),
    );
  }
  return {
    cpuName: text(o.cpuName, `${p}.cpuName`),
    recordedOn: isoDate(o.recordedAt, `${p}.recordedAt`),
    threads,
    summary: {
      benchVersion: int(report.benchVersion, `${p}.report.benchVersion`, LIMIT.version),
      results,
    },
  };
}
