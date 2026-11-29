import type { BenchHistoryEntry } from '@/shared/generated/BenchHistoryEntry';
import type { BenchResult } from '@/shared/generated/BenchResult';
import type { CpuInfo } from '@/shared/generated/CpuInfo';
import type { GraphicsInfo } from '@/shared/generated/GraphicsInfo';
import type { MainboardInfo } from '@/shared/generated/MainboardInfo';
import type { MemoryInfo } from '@/shared/generated/MemoryInfo';
import type { OsInfo } from '@/shared/generated/OsInfo';

export const BOARD_SERIAL = 'MB-SERIAL-123456';
export const DIMM_SERIAL = 'DIMM-SERIAL-ABCDEF';
export const HOSTNAME = 'PC-DO-FULANO';

export const os: OsInfo = {
  name: 'Windows',
  longVersion: 'Windows 11 Pro',
  kernelVersion: '26300',
  arch: 'x86_64',
  hostname: HOSTNAME,
};

export const cpu: CpuInfo = {
  name: 'AMD Ryzen 7 5800X 8-Core Processor',
  vendor: 'AuthenticAMD',
  codename: 'Vermeer',
  socket: 'AM4',
  processNm: null,
  revision: null,
  family: 0xf,
  model: 0x1,
  stepping: 0,
  extFamily: 0x19,
  extModel: 0x21,
  cores: 8,
  threads: 16,
  hybrid: {
    performanceCores: 6,
    efficientCores: 8,
    performanceThreads: 12,
    efficientThreads: 8,
    kindsPerThread: [],
  },
  hyperthreading: true,
  virtualizationSupported: true,
  baseClockMhz: 3800,
  maxClockMhz: 4700,
  busClockMhz: 100,
  currentClockMhz: 3800,
  cache: {
    l1Data: { sizeKb: 32, ways: 8, lineSize: 64, sets: 64 },
    l1Inst: { sizeKb: 32, ways: 8, lineSize: 64, sets: 64 },
    l2: { sizeKb: 512, ways: 8, lineSize: 64, sets: 1024 },
    l3: { sizeKb: 32768, ways: 16, lineSize: 64, sets: 32768 },
  },
  instructionSets: ['SSE4.2', 'AVX2'],
  tdpW: null,
  bootTimeSec: 1_700_000_000,
};

export const mainboard: MainboardInfo = {
  manufacturer: 'ASUSTeK COMPUTER INC.',
  product: 'TUF GAMING B550-PLUS <script>alert(1)</script>',
  version: 'Rev X.0x',
  serial: BOARD_SERIAL,
  chassisManufacturer: 'System manufacturer',
  chassisModel: 'System Product Name',
  chipset: {
    northbridge: {
      vendor: 'Advanced Micro Devices, Inc. [AMD]',
      name: 'Starship/Matisse Root Complex',
      vendorId: 0x1022,
      deviceId: 0x1480,
      revision: 0,
    },
    southbridge: {
      vendor: 'Advanced Micro Devices, Inc. [AMD]',
      name: 'FCH LPC Bridge',
      vendorId: 0x1022,
      deviceId: 0x790e,
      revision: 0x51,
    },
  },
  bios: {
    vendor: 'American Megatrends Inc.',
    version: '3607',
    smbiosVersion: '3.3',
    releaseDate: '2024-03-01',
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
  dramFrequencyMhz: 1600,
  channels: { configuration: 'dual', detected: 2 },
  modules: [
    {
      slot: 'DIMM_A2',
      bank: 'BANK 1',
      sizeBytes: 17_179_869_184,
      memoryType: 'DDR4',
      formFactor: 'DIMM',
      speedMhz: 3200,
      configuredSpeedMhz: 3200,
      manufacturer: 'Kingston',
      partNumber: 'KF3200C16D4/16GX',
      serial: DIMM_SERIAL,
      dataWidth: 64,
      totalWidth: 64,
      voltageV: 1.35,
      rank: 2,
      minVoltageV: 1.2,
      maxVoltageV: 1.35,
    },
    {
      slot: 'DIMM_B2',
      bank: 'BANK 3',
      sizeBytes: 17_179_869_184,
      memoryType: 'DDR4',
      formFactor: 'DIMM',
      speedMhz: 3200,
      configuredSpeedMhz: 3200,
      manufacturer: 'Kingston',
      partNumber: 'KF3200C16D4/16GX',
      serial: null,
      dataWidth: 64,
      totalWidth: 64,
      voltageV: 1.35,
      rank: 2,
      minVoltageV: 1.2,
      maxVoltageV: 1.35,
    },
  ],
  spdStatus: null,
};

export const graphics: GraphicsInfo = {
  adapters: [
    {
      name: 'NVIDIA GeForce RTX 3070',
      vendor: 'nvidia',
      vendorId: 0x10de,
      deviceId: 0x2484,
      subsysId: 0x1234,
      revision: 0xa1,
      kind: 'dedicated',
      dedicatedMemoryBytes: 8_589_934_592,
      sharedMemoryBytes: 17_179_869_184,
      driverVersion: '32.0.15.6094',
      driverDate: '2024-08-01',
      videoProcessor: 'NVIDIA GeForce RTX 3070',
      currentResolution: { width: 2560, height: 1440 },
      refreshRateHz: 144,
      pcieLink: {
        currentSpeedGts: 2.5,
        currentWidth: 16,
        currentGeneration: 1,
        maxSpeedGts: 16,
        maxWidth: 16,
        maxGeneration: 4,
      },
      temperatureC: 41.5,
      nvidia: {
        gpuClockMhz: 210,
        memoryClockMhz: 405,
        maxGpuClockMhz: 2100,
        maxMemoryClockMhz: 7001,
        temperatureC: 41,
        gpuUtilizationPct: 3,
        memoryUtilizationPct: 1,
        powerW: 18.5,
        memoryTotalBytes: 8_589_934_592,
        memoryUsedBytes: 1_073_741_824,
        vbiosVersion: '94.04.25.00.6B',
        cudaCores: 5888,
      },
    },
  ],
};

function result(name: string, unit: string, single: number, multi: number): BenchResult {
  return {
    name,
    unit,
    singleThread: { throughput: single, iterations: 100, durationMs: 3000, threadCount: 1 },
    multiThread: { throughput: multi, iterations: 800, durationMs: 3000, threadCount: 16 },
    scaling: multi / single,
  };
}

export function benchEntry(id = '20261128T120000000Z', factor = 1): BenchHistoryEntry {
  return {
    id,
    recordedAt: '2026-11-28T12:00:00Z',
    appVersion: '0.4.0',
    cpuName: cpu.name,
    durationSecs: 3,
    report: {
      benchVersion: 1,
      sha256: result('sha256', 'B/s', 2e9 * factor, 16e9 * factor),
      aes256: result('aes256', 'B/s', 1e9 * factor, 8e9 * factor),
      prime: result('prime', 'numbers/s', 5e8 * factor, 4e9 * factor),
      totalDurationMs: 18_000,
    },
  };
}
