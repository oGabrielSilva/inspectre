// Monta, serializa e valida o relatório `inspectre.report/1`.
//
// `buildReport` roda no app, a partir dos dados dos probes. `parseReport`
// roda em quem abre um link: o conteúdo é de terceiros, então tudo é
// conferido campo a campo e o objeto é reconstruído só com os campos do
// formato (campo extra é descartado).

import type { BenchReport } from '@/shared/generated/BenchReport';
import type { CpuInfo } from '@/shared/generated/CpuInfo';
import type { GraphicsInfo } from '@/shared/generated/GraphicsInfo';
import type { MainboardInfo } from '@/shared/generated/MainboardInfo';
import type { MemoryInfo } from '@/shared/generated/MemoryInfo';

import {
  BENCH_VERSION,
  BENCH_WORKLOADS,
  REPORT_SCHEMA,
  type BenchWorkloadId,
  type SharedBench,
  type SharedCpu,
  type SharedGraphics,
  type SharedMainboard,
  type SharedMemory,
  type SharedMemoryModule,
  type SharedReport,
} from './schema';

export type ReportSources = {
  cpu: CpuInfo | null;
  mainboard: MainboardInfo | null;
  memory: MemoryInfo | null;
  graphics: GraphicsInfo | null;
  bench: BenchReport | null;
};

export type ReportSection = keyof ReportSources;

export const REPORT_SECTIONS: readonly ReportSection[] = [
  'cpu',
  'mainboard',
  'memory',
  'graphics',
  'bench',
];

export type ShareOptions = {
  sections: Record<ReportSection, boolean>;
  /** Desligado por padrão: seriais da placa-mãe e dos módulos de memória. */
  includeSerials: boolean;
};

export type ReportMeta = { appVersion: string; createdOn: string };

export function defaultShareOptions(): ShareOptions {
  return {
    sections: { cpu: true, mainboard: true, memory: true, graphics: true, bench: true },
    includeSerials: false,
  };
}

/** Data local AAAA-MM-DD, sem hora. */
export function localDate(now = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

export function buildReport(
  sources: ReportSources,
  options: ShareOptions,
  meta: ReportMeta,
): SharedReport {
  const on = (section: ReportSection) => options.sections[section];
  return {
    schema: REPORT_SCHEMA,
    appVersion: meta.appVersion,
    createdOn: meta.createdOn,
    cpu: on('cpu') && sources.cpu ? fromCpu(sources.cpu) : null,
    mainboard:
      on('mainboard') && sources.mainboard
        ? fromMainboard(sources.mainboard, options.includeSerials)
        : null,
    memory:
      on('memory') && sources.memory ? fromMemory(sources.memory, options.includeSerials) : null,
    graphics: on('graphics') && sources.graphics ? fromGraphics(sources.graphics) : null,
    bench: on('bench') && sources.bench ? toSharedBench(sources.bench) : null,
  };
}

/** O texto exato que a prévia mostra e que vai, comprimido, no link. */
export function serializeReport(report: SharedReport): string {
  return JSON.stringify(report, null, 2);
}

function fromCpu(cpu: CpuInfo): SharedCpu {
  return {
    name: cpu.name,
    vendor: cpu.vendor,
    codename: cpu.codename,
    socket: cpu.socket,
    family: cpu.family,
    model: cpu.model,
    stepping: cpu.stepping,
    cores: cpu.cores,
    threads: cpu.threads,
    baseClockMhz: cpu.baseClockMhz,
    maxClockMhz: cpu.maxClockMhz,
    cacheKb: {
      l1d: cpu.cache.l1Data?.sizeKb ?? null,
      l1i: cpu.cache.l1Inst?.sizeKb ?? null,
      l2: cpu.cache.l2?.sizeKb ?? null,
      l3: cpu.cache.l3?.sizeKb ?? null,
    },
    instructionSets: [...cpu.instructionSets],
  };
}

function fromMainboard(board: MainboardInfo, includeSerials: boolean): SharedMainboard {
  return {
    manufacturer: board.manufacturer,
    product: board.product,
    version: board.version,
    bios: {
      vendor: board.bios.vendor,
      version: board.bios.version,
      releaseDate: board.bios.releaseDate,
      firmwareType: board.bios.firmwareType,
    },
    secureBoot: board.security.secureBoot,
    tpmSpecVersion: board.security.tpmPresent ? board.security.tpmSpecVersion : null,
    ...(includeSerials ? { serial: board.serial } : {}),
  };
}

function fromMemory(memory: MemoryInfo, includeSerials: boolean): SharedMemory {
  return {
    totalBytes: memory.totalBytes,
    slotsTotal: memory.slotsTotal,
    slotsPopulated: memory.slotsPopulated,
    channels: memory.channels.configuration,
    ecc: memory.eccSupported,
    modules: memory.modules.map((m): SharedMemoryModule => ({
      slot: m.slot,
      sizeBytes: m.sizeBytes,
      memoryType: m.memoryType,
      speedMhz: m.speedMhz,
      configuredSpeedMhz: m.configuredSpeedMhz,
      manufacturer: m.manufacturer,
      partNumber: m.partNumber,
      ...(includeSerials ? { serial: m.serial } : {}),
    })),
  };
}

function fromGraphics(graphics: GraphicsInfo): SharedGraphics {
  return {
    adapters: graphics.adapters.map((a) => ({
      name: a.name,
      vendor: a.vendor,
      kind: a.kind,
      dedicatedMemoryBytes: a.dedicatedMemoryBytes,
      driverVersion: a.driverVersion,
    })),
  };
}

/** O bench local no formato do link, para comparar com outro relatório. */
export function toSharedBench(bench: BenchReport): SharedBench {
  const byId: Record<BenchWorkloadId, BenchReport['sha256']> = {
    sha256: bench.sha256,
    aes256: bench.aes256,
    prime: bench.prime,
  };
  return {
    benchVersion: BENCH_VERSION,
    workloads: BENCH_WORKLOADS.map((id) => {
      const r = byId[id];
      return {
        id,
        unit: r.unit,
        singleThread: r.singleThread.throughput,
        multiThread: r.multiThread.throughput,
        threads: r.multiThread.threadCount,
        scaling: r.scaling,
      };
    }),
  };
}

// ---------------------------------------------------------------------------
// Validação de conteúdo vindo de um link

export class ReportFormatError extends Error {
  readonly path: string;

  constructor(path: string) {
    super(`campo inválido: ${path}`);
    this.name = 'ReportFormatError';
    this.path = path;
  }
}

const MAX_TEXT = 256;
const MAX_LIST = 64;
const MAX_INSTRUCTION_SETS = 256;

type Obj = Record<string, unknown>;

function obj(value: unknown, path: string): Obj {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new ReportFormatError(path);
  }
  return value as Obj;
}

function text(value: unknown, path: string): string {
  if (typeof value !== 'string' || value.length > MAX_TEXT) throw new ReportFormatError(path);
  return value;
}

function optText(value: unknown, path: string): string | null {
  return value === null ? null : text(value, path);
}

function num(value: unknown, path: string): number {
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) {
    throw new ReportFormatError(path);
  }
  return value;
}

function optNum(value: unknown, path: string): number | null {
  return value === null ? null : num(value, path);
}

function bool(value: unknown, path: string): boolean {
  if (typeof value !== 'boolean') throw new ReportFormatError(path);
  return value;
}

function optBool(value: unknown, path: string): boolean | null {
  return value === null ? null : bool(value, path);
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[], path: string): T {
  if (typeof value !== 'string' || !allowed.includes(value as T)) {
    throw new ReportFormatError(path);
  }
  return value as T;
}

function list<T>(value: unknown, path: string, max: number, item: (v: unknown, p: string) => T) {
  if (!Array.isArray(value) || value.length > max) throw new ReportFormatError(path);
  return value.map((v, i) => item(v, `${path}[${i}]`));
}

function section<T>(value: unknown, path: string, parse: (o: Obj, p: string) => T): T | null {
  return value === null ? null : parse(obj(value, path), path);
}

/** Valida o JSON de um link e devolve só os campos do formato. */
export function parseReport(json: string): SharedReport {
  let raw: unknown;
  try {
    raw = JSON.parse(json);
  } catch {
    throw new ReportFormatError('$');
  }
  const root = obj(raw, '$');
  if (root.schema !== REPORT_SCHEMA) throw new ReportFormatError('schema');
  const createdOn = text(root.createdOn, 'createdOn');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(createdOn)) throw new ReportFormatError('createdOn');

  return {
    schema: REPORT_SCHEMA,
    appVersion: text(root.appVersion, 'appVersion'),
    createdOn,
    cpu: section(root.cpu, 'cpu', parseCpu),
    mainboard: section(root.mainboard, 'mainboard', parseMainboard),
    memory: section(root.memory, 'memory', parseMemory),
    graphics: section(root.graphics, 'graphics', parseGraphics),
    bench: section(root.bench, 'bench', parseBench),
  };
}

function parseCpu(o: Obj, p: string): SharedCpu {
  const cache = obj(o.cacheKb, `${p}.cacheKb`);
  return {
    name: text(o.name, `${p}.name`),
    vendor: text(o.vendor, `${p}.vendor`),
    codename: optText(o.codename, `${p}.codename`),
    socket: optText(o.socket, `${p}.socket`),
    family: num(o.family, `${p}.family`),
    model: num(o.model, `${p}.model`),
    stepping: num(o.stepping, `${p}.stepping`),
    cores: num(o.cores, `${p}.cores`),
    threads: num(o.threads, `${p}.threads`),
    baseClockMhz: optNum(o.baseClockMhz, `${p}.baseClockMhz`),
    maxClockMhz: optNum(o.maxClockMhz, `${p}.maxClockMhz`),
    cacheKb: {
      l1d: optNum(cache.l1d, `${p}.cacheKb.l1d`),
      l1i: optNum(cache.l1i, `${p}.cacheKb.l1i`),
      l2: optNum(cache.l2, `${p}.cacheKb.l2`),
      l3: optNum(cache.l3, `${p}.cacheKb.l3`),
    },
    instructionSets: list(o.instructionSets, `${p}.instructionSets`, MAX_INSTRUCTION_SETS, text),
  };
}

function parseMainboard(o: Obj, p: string): SharedMainboard {
  const bios = obj(o.bios, `${p}.bios`);
  return {
    manufacturer: optText(o.manufacturer, `${p}.manufacturer`),
    product: optText(o.product, `${p}.product`),
    version: optText(o.version, `${p}.version`),
    bios: {
      vendor: optText(bios.vendor, `${p}.bios.vendor`),
      version: optText(bios.version, `${p}.bios.version`),
      releaseDate: optText(bios.releaseDate, `${p}.bios.releaseDate`),
      firmwareType: oneOf(bios.firmwareType, ['bios', 'uefi', 'unknown'], `${p}.bios.firmwareType`),
    },
    secureBoot: optBool(o.secureBoot, `${p}.secureBoot`),
    tpmSpecVersion: optText(o.tpmSpecVersion, `${p}.tpmSpecVersion`),
    ...('serial' in o ? { serial: optText(o.serial, `${p}.serial`) } : {}),
  };
}

function parseMemory(o: Obj, p: string): SharedMemory {
  return {
    totalBytes: num(o.totalBytes, `${p}.totalBytes`),
    slotsTotal: num(o.slotsTotal, `${p}.slotsTotal`),
    slotsPopulated: num(o.slotsPopulated, `${p}.slotsPopulated`),
    channels: oneOf(o.channels, ['single', 'dual', 'triple', 'quad', 'unknown'], `${p}.channels`),
    ecc: bool(o.ecc, `${p}.ecc`),
    modules: list(o.modules, `${p}.modules`, MAX_LIST, (v, mp) => {
      const m = obj(v, mp);
      return {
        slot: text(m.slot, `${mp}.slot`),
        sizeBytes: num(m.sizeBytes, `${mp}.sizeBytes`),
        memoryType: optText(m.memoryType, `${mp}.memoryType`),
        speedMhz: optNum(m.speedMhz, `${mp}.speedMhz`),
        configuredSpeedMhz: optNum(m.configuredSpeedMhz, `${mp}.configuredSpeedMhz`),
        manufacturer: optText(m.manufacturer, `${mp}.manufacturer`),
        partNumber: optText(m.partNumber, `${mp}.partNumber`),
        ...('serial' in m ? { serial: optText(m.serial, `${mp}.serial`) } : {}),
      };
    }),
  };
}

function parseGraphics(o: Obj, p: string): SharedGraphics {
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
        dedicatedMemoryBytes: num(a.dedicatedMemoryBytes, `${ap}.dedicatedMemoryBytes`),
        driverVersion: optText(a.driverVersion, `${ap}.driverVersion`),
      };
    }),
  };
}

function parseBench(o: Obj, p: string): SharedBench {
  if (o.benchVersion !== BENCH_VERSION) throw new ReportFormatError(`${p}.benchVersion`);
  return {
    benchVersion: BENCH_VERSION,
    workloads: list(o.workloads, `${p}.workloads`, BENCH_WORKLOADS.length, (v, wp) => {
      const w = obj(v, wp);
      return {
        id: oneOf(w.id, BENCH_WORKLOADS, `${wp}.id`),
        unit: text(w.unit, `${wp}.unit`),
        singleThread: num(w.singleThread, `${wp}.singleThread`),
        multiThread: num(w.multiThread, `${wp}.multiThread`),
        threads: num(w.threads, `${wp}.threads`),
        scaling: num(w.scaling, `${wp}.scaling`),
      };
    }),
  };
}
