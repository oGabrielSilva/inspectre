import {
  formatBytes,
  formatCacheSize,
  formatChipset,
  formatHex,
  formatMhz,
  formatPcieLink,
  formatTemperature,
  formatThroughput,
  summarizeHybrid,
} from '@/shared/format';
import type { BenchResult } from '@/shared/generated/BenchResult';
import type { CacheLevel } from '@/shared/generated/CacheLevel';
import type { NvidiaDetails } from '@/shared/generated/NvidiaDetails';

import type { InspectreReport } from './build';

export type Translate = (key: string, named?: Record<string, unknown>) => string;

export type ReportRow = { label: string; value: string };
export type ReportGroup = { title?: string; rows: ReportRow[] };
export type ReportSection = { title: string; groups: ReportGroup[] };

/**
 * Converte o relatório em seções de rótulo e valor, já traduzidas e
 * formatadas. TXT e HTML desenham a mesma lista, cada um no seu formato.
 */
export function reportSections(report: InspectreReport, t: Translate): ReportSection[] {
  const unavailable = t('common.states.unavailable');
  const hidden = t('report.hidden');
  const redacted = new Set(report.privacy.redactedFields);

  function value<T>(path: string, raw: T | null | undefined, format?: (v: T) => string): string {
    if (redacted.has(path)) return hidden;
    if (raw === null || raw === undefined || raw === '') return unavailable;
    return format ? format(raw) : String(raw);
  }

  const row = <T>(
    label: string,
    path: string,
    raw: T | null | undefined,
    format?: (v: T) => string,
  ): ReportRow => ({ label: t(label), value: value(path, raw, format) });

  /** Bloco NVIDIA (NVML); só aparece em GPU NVIDIA com driver. */
  function nvidiaRows(nvidia: NvidiaDetails | null, base: string): ReportRow[] {
    if (!nvidia) return [];
    const key = (field: string) => `graphics.fields.nvidia.${field}`;
    return [
      row(key('gpuClock'), `${base}.gpuClockMhz`, nvidia.gpuClockMhz, formatMhz),
      row(key('maxGpuClock'), `${base}.maxGpuClockMhz`, nvidia.maxGpuClockMhz, formatMhz),
      row(key('memoryClock'), `${base}.memoryClockMhz`, nvidia.memoryClockMhz, formatMhz),
      row(key('maxMemoryClock'), `${base}.maxMemoryClockMhz`, nvidia.maxMemoryClockMhz, formatMhz),
      row(
        key('gpuUtilization'),
        `${base}.gpuUtilizationPct`,
        nvidia.gpuUtilizationPct,
        (v) => `${v}%`,
      ),
      row(key('power'), `${base}.powerW`, nvidia.powerW, (v) => `${v.toFixed(1)} W`),
      row(key('memoryUsed'), `${base}.memoryUsedBytes`, nvidia.memoryUsedBytes, (v) =>
        formatBytes(v),
      ),
      row(key('cudaCores'), `${base}.cudaCores`, nvidia.cudaCores),
      row(key('vbios'), `${base}.vbiosVersion`, nvidia.vbiosVersion),
    ];
  }

  const sections: ReportSection[] = [];

  if (report.os) {
    const os = report.os;
    sections.push({
      title: t('report.sections.os'),
      groups: [
        {
          rows: [
            row('report.fields.osName', 'os.name', os.name),
            row('report.fields.osVersion', 'os.longVersion', os.longVersion),
            row('report.fields.kernel', 'os.kernelVersion', os.kernelVersion),
            row('report.fields.arch', 'os.arch', os.arch),
            row('report.fields.hostname', 'os.hostname', os.hostname),
          ],
        },
      ],
    });
  }

  if (report.cpu) {
    const cpu = report.cpu;
    const yesNo = (active: string, inactive: string) => (v: boolean) => t(v ? active : inactive);
    const cache = (level: CacheLevel) =>
      `${formatCacheSize(level.sizeKb)}, ${level.ways} ${t('cpu.fields.cache.ways')}, ` +
      `${t('cpu.fields.cache.lineSize')} ${level.lineSize} B`;
    sections.push({
      title: t('cpu.title'),
      groups: [
        {
          rows: [
            row('cpu.fields.name', 'cpu.name', cpu.name),
            row('cpu.fields.vendor', 'cpu.vendor', cpu.vendor),
            row('cpu.fields.codename', 'cpu.codename', cpu.codename),
            row('cpu.fields.socket', 'cpu.socket', cpu.socket),
            row('cpu.fields.process', 'cpu.processNm', cpu.processNm, (v) => `${v} nm`),
            row('cpu.fields.revision', 'cpu.revision', cpu.revision),
            row('cpu.fields.family', 'cpu.family', cpu.family, formatHex),
            row('cpu.fields.model', 'cpu.model', cpu.model, formatHex),
            row('cpu.fields.stepping', 'cpu.stepping', cpu.stepping),
            row('cpu.fields.extFamily', 'cpu.extFamily', cpu.extFamily, formatHex),
            row('cpu.fields.extModel', 'cpu.extModel', cpu.extModel, formatHex),
            row('cpu.fields.cores', 'cpu.cores', cpu.cores),
            row('cpu.fields.threads', 'cpu.threads', cpu.threads),
            row('cpu.fields.hybrid', 'cpu.hybrid', cpu.hybrid, summarizeHybrid),
            row(
              'cpu.fields.hyperthreading',
              'cpu.hyperthreading',
              cpu.hyperthreading,
              yesNo('cpu.states.active', 'cpu.states.inactive'),
            ),
            row(
              'cpu.fields.virtualization',
              'cpu.virtualizationSupported',
              cpu.virtualizationSupported,
              yesNo('cpu.states.supported', 'cpu.states.unsupported'),
            ),
            row('cpu.fields.tdp', 'cpu.tdpW', cpu.tdpW, (v) => `${v} W`),
          ],
        },
        {
          title: t('cpu.sections.clock'),
          rows: [
            row('cpu.fields.clock.base', 'cpu.baseClockMhz', cpu.baseClockMhz, formatMhz),
            row('cpu.fields.clock.max', 'cpu.maxClockMhz', cpu.maxClockMhz, formatMhz),
            row('cpu.fields.clock.current', 'cpu.currentClockMhz', cpu.currentClockMhz, formatMhz),
            row('cpu.fields.clock.bus', 'cpu.busClockMhz', cpu.busClockMhz, formatMhz),
          ],
        },
        {
          title: t('cpu.sections.cache'),
          rows: [
            row('cpu.fields.cache.l1Data', 'cpu.cache.l1Data', cpu.cache.l1Data, cache),
            row('cpu.fields.cache.l1Inst', 'cpu.cache.l1Inst', cpu.cache.l1Inst, cache),
            row('cpu.fields.cache.l2', 'cpu.cache.l2', cpu.cache.l2, cache),
            row('cpu.fields.cache.l3', 'cpu.cache.l3', cpu.cache.l3, cache),
          ],
        },
        {
          rows: [
            row('cpu.fields.instructions', 'cpu.instructionSets', cpu.instructionSets, (v) =>
              v.length ? v.join(', ') : unavailable,
            ),
          ],
        },
      ],
    });
  }

  if (report.mainboard) {
    const board = report.mainboard;
    const state = (v: boolean) => t(v ? 'mainboard.states.enabled' : 'mainboard.states.disabled');
    sections.push({
      title: t('mainboard.title'),
      groups: [
        {
          rows: [
            row('mainboard.fields.manufacturer', 'mainboard.manufacturer', board.manufacturer),
            row('mainboard.fields.product', 'mainboard.product', board.product),
            row('mainboard.fields.version', 'mainboard.version', board.version),
            row('mainboard.fields.serial', 'mainboard.serial', board.serial),
            row(
              'mainboard.fields.chassisManufacturer',
              'mainboard.chassisManufacturer',
              board.chassisManufacturer,
            ),
            row('mainboard.fields.chassisModel', 'mainboard.chassisModel', board.chassisModel),
          ],
        },
        {
          title: t('mainboard.sections.chipset'),
          rows: [
            row(
              'mainboard.fields.chipset.northbridge',
              'mainboard.chipset.northbridge',
              board.chipset.northbridge,
              formatChipset,
            ),
            row(
              'mainboard.fields.chipset.southbridge',
              'mainboard.chipset.southbridge',
              board.chipset.southbridge,
              formatChipset,
            ),
          ],
        },
        {
          title: t('mainboard.sections.bios'),
          rows: [
            row('mainboard.fields.bios.vendor', 'mainboard.bios.vendor', board.bios.vendor),
            row('mainboard.fields.bios.version', 'mainboard.bios.version', board.bios.version),
            row(
              'mainboard.fields.bios.smbiosVersion',
              'mainboard.bios.smbiosVersion',
              board.bios.smbiosVersion,
            ),
            row(
              'mainboard.fields.bios.releaseDate',
              'mainboard.bios.releaseDate',
              board.bios.releaseDate,
            ),
            row(
              'mainboard.fields.bios.firmwareType',
              'mainboard.bios.firmwareType',
              board.bios.firmwareType,
              (v) => t(`mainboard.states.${v}`),
            ),
          ],
        },
        {
          title: t('mainboard.sections.security'),
          rows: [
            row(
              'mainboard.fields.security.secureBoot',
              'mainboard.security.secureBoot',
              board.security.secureBoot,
              state,
            ),
            row(
              'mainboard.fields.security.tpmPresent',
              'mainboard.security.tpmPresent',
              board.security.tpmPresent,
              (v) => t(v ? 'mainboard.states.present' : 'mainboard.states.absent'),
            ),
            row(
              'mainboard.fields.security.tpmEnabled',
              'mainboard.security.tpmEnabled',
              board.security.tpmEnabled,
              state,
            ),
            row(
              'mainboard.fields.security.tpmSpecVersion',
              'mainboard.security.tpmSpecVersion',
              board.security.tpmSpecVersion,
            ),
          ],
        },
      ],
    });
  }

  if (report.memory) {
    const mem = report.memory;
    sections.push({
      title: t('memory.title'),
      groups: [
        {
          rows: [
            row('memory.fields.total', 'memory.totalBytes', mem.totalBytes, (v) => formatBytes(v)),
            row(
              'memory.fields.maxSupported',
              'memory.maxSupportedBytes',
              mem.maxSupportedBytes,
              (v) => formatBytes(v),
            ),
            {
              label: t('memory.fields.slots'),
              value: `${mem.slotsPopulated} / ${mem.slotsTotal ?? unavailable}`,
            },
            row(
              'memory.fields.dramFrequency',
              'memory.dramFrequencyMhz',
              mem.dramFrequencyMhz,
              formatMhz,
            ),
            row('memory.fields.channels', 'memory.channels', mem.channels.configuration, (v) =>
              t(`memory.states.${v}`),
            ),
            row('memory.fields.ecc', 'memory.eccSupported', mem.eccSupported, (v) =>
              t(v ? 'memory.states.supported' : 'memory.states.unsupported'),
            ),
          ],
        },
        ...mem.modules.map((module, index) => {
          const base = `memory.modules[${index}]`;
          return {
            title: `${t('memory.fields.module.slot')} ${module.slot}`,
            rows: [
              row('memory.fields.module.bank', `${base}.bank`, module.bank),
              row('memory.fields.module.size', `${base}.sizeBytes`, module.sizeBytes, (v) =>
                formatBytes(v),
              ),
              row('memory.fields.module.type', `${base}.memoryType`, module.memoryType),
              row('memory.fields.module.formFactor', `${base}.formFactor`, module.formFactor),
              row(
                'memory.fields.module.speed',
                `${base}.speedMhz`,
                module.speedMhz,
                (v) => `${v} MT/s`,
              ),
              row(
                'memory.fields.module.configuredSpeed',
                `${base}.configuredSpeedMhz`,
                module.configuredSpeedMhz,
                (v) => `${v} MT/s`,
              ),
              row('memory.fields.module.manufacturer', `${base}.manufacturer`, module.manufacturer),
              row('memory.fields.module.partNumber', `${base}.partNumber`, module.partNumber),
              row('memory.fields.module.serial', `${base}.serial`, module.serial),
              row(
                'memory.fields.module.voltage',
                `${base}.voltageV`,
                module.voltageV,
                (v) => `${v} V`,
              ),
              row('memory.fields.module.rank', `${base}.rank`, module.rank),
              row(
                'memory.fields.module.voltageRange',
                `${base}.minVoltageV`,
                module.minVoltageV !== null && module.maxVoltageV !== null
                  ? `${module.minVoltageV.toFixed(2)}–${module.maxVoltageV.toFixed(2)} V`
                  : null,
              ),
              row(
                'memory.fields.module.width',
                `${base}.dataWidth`,
                module.dataWidth,
                (v) => `${v} bit`,
              ),
            ],
          };
        }),
      ],
    });
  }

  if (report.graphics) {
    sections.push({
      title: t('graphics.title'),
      groups: report.graphics.adapters.map((adapter, index) => {
        const base = `graphics.adapters[${index}]`;
        return {
          title: adapter.name,
          rows: [
            row('graphics.fields.vendor', `${base}.vendor`, adapter.vendor, (v) =>
              t(`graphics.vendors.${v}`),
            ),
            row('graphics.fields.kind', `${base}.kind`, adapter.kind, (v) =>
              t(`graphics.kinds.${v}`),
            ),
            row(
              'graphics.fields.dedicatedMemory',
              `${base}.dedicatedMemoryBytes`,
              adapter.dedicatedMemoryBytes,
              (v) => formatBytes(v),
            ),
            row(
              'graphics.fields.sharedMemory',
              `${base}.sharedMemoryBytes`,
              adapter.sharedMemoryBytes,
              (v) => formatBytes(v),
            ),
            row('graphics.fields.driverVersion', `${base}.driverVersion`, adapter.driverVersion),
            row('graphics.fields.driverDate', `${base}.driverDate`, adapter.driverDate),
            row('graphics.fields.videoProcessor', `${base}.videoProcessor`, adapter.videoProcessor),
            row(
              'graphics.fields.resolution',
              `${base}.currentResolution`,
              adapter.currentResolution,
              (v) => `${v.width} × ${v.height}`,
            ),
            row(
              'graphics.fields.refreshRate',
              `${base}.refreshRateHz`,
              adapter.refreshRateHz,
              (v) => `${v} Hz`,
            ),
            row(
              'graphics.fields.pcieCurrent',
              `${base}.pcieLink`,
              adapter.pcieLink &&
                formatPcieLink(
                  adapter.pcieLink.currentGeneration,
                  adapter.pcieLink.currentWidth,
                  adapter.pcieLink.currentSpeedGts,
                ),
            ),
            row(
              'graphics.fields.pcieMax',
              `${base}.pcieLink`,
              adapter.pcieLink &&
                formatPcieLink(
                  adapter.pcieLink.maxGeneration,
                  adapter.pcieLink.maxWidth,
                  adapter.pcieLink.maxSpeedGts,
                ),
            ),
            row(
              'graphics.fields.temperature',
              `${base}.temperatureC`,
              adapter.temperatureC,
              formatTemperature,
            ),
            ...nvidiaRows(adapter.nvidia, `${base}.nvidia`),
            row('graphics.fields.vendorId', `${base}.vendorId`, adapter.vendorId, (v) =>
              formatHex(v),
            ),
            row('graphics.fields.deviceId', `${base}.deviceId`, adapter.deviceId, (v) =>
              formatHex(v),
            ),
            row('graphics.fields.subsysId', `${base}.subsysId`, adapter.subsysId, (v) =>
              formatHex(v),
            ),
            row('graphics.fields.revision', `${base}.revision`, adapter.revision, (v) =>
              formatHex(v),
            ),
          ],
        };
      }),
    });
  }

  if (report.bench) {
    const entry = report.bench;
    const workload = (key: string, result: BenchResult): ReportRow => ({
      label: t(`bench.workloads.${key}`),
      value:
        `${t('bench.fields.singleThread')}: ${formatThroughput(result.singleThread.throughput, result.unit)} · ` +
        `${t('bench.fields.multiThread')}: ${formatThroughput(result.multiThread.throughput, result.unit)} · ` +
        `${t('bench.fields.scaling')}: ${result.scaling.toFixed(2)}x`,
    });
    sections.push({
      title: t('bench.title'),
      groups: [
        {
          rows: [
            row('report.fields.recordedAt', 'bench.recordedAt', entry.recordedAt),
            row('report.fields.cpuName', 'bench.cpuName', entry.cpuName),
            row('report.fields.appVersion', 'bench.appVersion', entry.appVersion),
            row(
              'report.fields.benchVersion',
              'bench.report.benchVersion',
              entry.report.benchVersion,
            ),
            row('bench.fields.duration', 'bench.durationSecs', entry.durationSecs, (v) => `${v} s`),
          ],
        },
        {
          rows: [
            workload('sha256', entry.report.sha256),
            workload('aes256', entry.report.aes256),
            workload('prime', entry.report.prime),
          ],
        },
      ],
    });
  }

  if (report.errors.length) {
    sections.push({
      title: t('report.sections.errors'),
      groups: [
        {
          rows: report.errors.map((error) => ({
            label: t(`report.sectionNames.${error.section}`),
            value: t(`errors.${error.code}.title`),
          })),
        },
      ],
    });
  }

  return sections;
}
