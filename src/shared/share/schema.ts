// Formato `inspectre.report/1`: o relatório de hardware que vai no link.
//
// É um contrato público e estável, separado dos tipos internos dos probes
// (que mudam a cada versão). Só entra o que serve para comparar máquinas.
// Ficam de fora de propósito: horário de boot, IDs PCI de subsistema,
// resolução e frequência da tela, data do driver. Seriais só entram com a
// chave "incluir números de série" ligada, e aí aparecem como campo `serial`;
// desligada, o campo nem existe no JSON.
//
// Pendência: a fase v0.4 (exportar JSON local) deve reusar este formato ou
// um superconjunto dele. Veja docs/relatorio-compartilhavel.md.

import type { ChannelConfig } from '@/shared/generated/ChannelConfig';
import type { FirmwareType } from '@/shared/generated/FirmwareType';
import type { GpuKind } from '@/shared/generated/GpuKind';
import type { GpuVendor } from '@/shared/generated/GpuVendor';

export const REPORT_SCHEMA = 'inspectre.report/1';

/** Versão das cargas do bench. Resultados de versões diferentes não se comparam. */
export const BENCH_VERSION = 1;

export const BENCH_WORKLOADS = ['sha256', 'aes256', 'prime'] as const;
export type BenchWorkloadId = (typeof BENCH_WORKLOADS)[number];

export type SharedReport = {
  schema: typeof REPORT_SCHEMA;
  appVersion: string;
  /** Só a data (AAAA-MM-DD), sem hora. */
  createdOn: string;
  cpu: SharedCpu | null;
  mainboard: SharedMainboard | null;
  memory: SharedMemory | null;
  graphics: SharedGraphics | null;
  bench: SharedBench | null;
};

export type SharedCpu = {
  name: string;
  vendor: string;
  codename: string | null;
  socket: string | null;
  family: number;
  model: number;
  stepping: number;
  cores: number;
  threads: number;
  baseClockMhz: number | null;
  maxClockMhz: number | null;
  cacheKb: { l1d: number | null; l1i: number | null; l2: number | null; l3: number | null };
  instructionSets: string[];
};

export type SharedMainboard = {
  manufacturer: string | null;
  product: string | null;
  version: string | null;
  bios: {
    vendor: string | null;
    version: string | null;
    releaseDate: string | null;
    firmwareType: FirmwareType;
  };
  secureBoot: boolean | null;
  tpmSpecVersion: string | null;
  serial?: string | null;
};

export type SharedMemoryModule = {
  slot: string;
  sizeBytes: number;
  memoryType: string | null;
  speedMhz: number | null;
  configuredSpeedMhz: number | null;
  manufacturer: string | null;
  partNumber: string | null;
  serial?: string | null;
};

export type SharedMemory = {
  totalBytes: number;
  slotsTotal: number;
  slotsPopulated: number;
  channels: ChannelConfig;
  ecc: boolean;
  modules: SharedMemoryModule[];
};

export type SharedGraphicsAdapter = {
  name: string;
  vendor: GpuVendor;
  kind: GpuKind;
  dedicatedMemoryBytes: number;
  driverVersion: string | null;
};

export type SharedGraphics = {
  adapters: SharedGraphicsAdapter[];
};

export type SharedBenchWorkload = {
  id: BenchWorkloadId;
  unit: string;
  singleThread: number;
  multiThread: number;
  threads: number;
  scaling: number;
};

export type SharedBench = {
  benchVersion: typeof BENCH_VERSION;
  workloads: SharedBenchWorkload[];
};
