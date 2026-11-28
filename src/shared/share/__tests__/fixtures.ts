import type { BenchReport } from '@/shared/generated/BenchReport';
import type { CpuInfo } from '@/shared/generated/CpuInfo';
import type { GraphicsInfo } from '@/shared/generated/GraphicsInfo';
import type { MainboardInfo } from '@/shared/generated/MainboardInfo';
import type { MemoryInfo } from '@/shared/generated/MemoryInfo';

export const BOARD_SERIAL = 'BSN-0001-SEGREDO';
export const MODULE_SERIAL = 'DIMM-SN-77AA';

export const cpu: CpuInfo = {
  name: 'AMD Ryzen 7 5800X3D 8-Core Processor',
  vendor: 'AuthenticAMD',
  codename: 'Vermeer',
  socket: 'AM4',
  processNm: null,
  revision: null,
  family: 25,
  model: 33,
  stepping: 2,
  extFamily: 10,
  extModel: 2,
  cores: 8,
  threads: 16,
  hyperthreading: true,
  virtualizationSupported: true,
  baseClockMhz: 3400,
  maxClockMhz: 4500,
  busClockMhz: 100,
  currentClockMhz: 3400,
  cache: {
    l1Data: { sizeKb: 32, ways: 8, lineSize: 64, sets: 64 },
    l1Inst: { sizeKb: 32, ways: 8, lineSize: 64, sets: 64 },
    l2: { sizeKb: 512, ways: 8, lineSize: 64, sets: 1024 },
    l3: { sizeKb: 98304, ways: 16, lineSize: 64, sets: 98304 },
  },
  instructionSets: ['SSE4.2', 'AVX', 'AVX2'],
  tdpW: null,
  bootTimeSec: 1_764_000_000,
};

export const mainboard: MainboardInfo = {
  manufacturer: 'ASUSTeK COMPUTER INC.',
  product: 'ROG STRIX B550-F GAMING',
  version: 'Rev X.0x',
  serial: BOARD_SERIAL,
  chassisManufacturer: 'Default string',
  chassisModel: null,
  bios: {
    vendor: 'American Megatrends Inc.',
    version: '3607',
    smbiosVersion: '3.3',
    releaseDate: '2024-03-15',
    firmwareType: 'uefi',
  },
  security: { secureBoot: true, tpmPresent: true, tpmEnabled: null, tpmSpecVersion: '2.0' },
};

export const memory: MemoryInfo = {
  totalBytes: 34_359_738_368,
  maxSupportedBytes: 137_438_953_472,
  slotsTotal: 4,
  slotsPopulated: 2,
  eccSupported: false,
  channels: { configuration: 'dual', detected: 2 },
  modules: [
    {
      slot: 'DIMM_A2',
      bank: 'BANK 1',
      sizeBytes: 17_179_869_184,
      memoryType: 'DDR4',
      formFactor: 'DIMM',
      speedMhz: 3600,
      configuredSpeedMhz: 3600,
      manufacturer: 'G Skill Intl',
      partNumber: 'F4-3600C16-16GVKC',
      serial: MODULE_SERIAL,
      dataWidth: 64,
      totalWidth: 64,
      voltageV: 1.35,
    },
  ],
};

export const graphics: GraphicsInfo = {
  adapters: [
    {
      name: 'NVIDIA GeForce RTX 3070',
      vendor: 'nvidia',
      vendorId: 0x10de,
      deviceId: 0x2484,
      subsysId: 0x12345678,
      revision: 161,
      kind: 'dedicated',
      dedicatedMemoryBytes: 8_589_934_592,
      sharedMemoryBytes: 17_179_869_184,
      driverVersion: '32.0.15.6094',
      driverDate: '2024-08-14',
      videoProcessor: 'NVIDIA GeForce RTX 3070',
      currentResolution: { width: 2560, height: 1440 },
      refreshRateHz: 165,
    },
  ],
};

function result(name: string, unit: string, single: number, multi: number) {
  return {
    name,
    unit,
    singleThread: { throughput: single, iterations: 10, durationMs: 3000, threadCount: 1 },
    multiThread: { throughput: multi, iterations: 80, durationMs: 3000, threadCount: 16 },
    scaling: multi / single,
  };
}

export const bench: BenchReport = {
  sha256: result('SHA-256', 'B/s', 1_000_000_000, 8_000_000_000),
  aes256: result('AES-256', 'B/s', 500_000_000, 4_000_000_000),
  prime: result('Crivo', 'numbers/s', 200_000_000, 1_400_000_000),
  totalDurationMs: 18_000,
};

export const sources = { cpu, mainboard, memory, graphics, bench };
