import type { ChipsetDevice } from '@/shared/generated/ChipsetDevice';
import type { HybridInfo } from '@/shared/generated/HybridInfo';

export function formatHex(value: number): string {
  return `0x${value.toString(16).toUpperCase().padStart(2, '0')}`;
}

export function formatMhz(value: NonNullable<unknown>): string {
  const mhz = Number(value);
  return mhz >= 1000 ? `${(mhz / 1000).toFixed(2)} GHz` : `${mhz} MHz`;
}

export function formatCacheSize(kb: number): string {
  return kb >= 1024 ? `${(kb / 1024).toFixed(0)} MB` : `${kb} KB`;
}

export function formatThroughput(value: number, unit: string): string {
  if (unit === 'B/s') {
    if (value >= 1e9) return `${(value / 1e9).toFixed(2)} GB/s`;
    if (value >= 1e6) return `${(value / 1e6).toFixed(2)} MB/s`;
    if (value >= 1e3) return `${(value / 1e3).toFixed(2)} KB/s`;
    return `${value.toFixed(0)} B/s`;
  }
  if (unit === 'numbers/s') {
    if (value >= 1e9) return `${(value / 1e9).toFixed(2)} G/s`;
    if (value >= 1e6) return `${(value / 1e6).toFixed(2)} M/s`;
    if (value >= 1e3) return `${(value / 1e3).toFixed(2)} K/s`;
    return `${value.toFixed(0)}/s`;
  }
  return `${value.toFixed(2)} ${unit}`;
}

export function formatBytes(bytes: number, fractionDigits = 1): string {
  if (bytes < 1024) return `${bytes} B`;
  const kib = bytes / 1024;
  if (kib < 1024) return `${kib.toFixed(fractionDigits)} KiB`;
  const mib = kib / 1024;
  if (mib < 1024) return `${mib.toFixed(fractionDigits)} MiB`;
  const gib = mib / 1024;
  if (gib < 1024) return `${gib.toFixed(fractionDigits)} GiB`;
  const tib = gib / 1024;
  return `${tib.toFixed(fractionDigits)} TiB`;
}

export function formatUptime(seconds: number): string {
  if (seconds < 60) return `${seconds}s`;
  const d = Math.floor(seconds / 86400);
  const h = Math.floor((seconds % 86400) / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  if (d > 0) return `${d}d ${h}h ${m}m`;
  if (h > 0) return `${h}h ${m}m`;
  return `${m}m`;
}

export function formatPercent(value: number | null, unavailable = '-'): string {
  if (value === null || !Number.isFinite(value)) return unavailable;
  const rounded = Math.round(value * 10) / 10;
  if (rounded === 0) return '0.0%';
  return `${rounded > 0 ? '+' : ''}${rounded.toFixed(1)}%`;
}

/** "PCIe 4.0 x16 (16 GT/s)"; omite o que o sistema não informou. */
export function formatPcieLink(
  generation: number | null,
  width: number | null,
  speedGts: number | null,
): string | null {
  if (generation === null && width === null && speedGts === null) return null;
  const parts = ['PCIe'];
  if (generation !== null) parts.push(`${generation}.0`);
  if (width !== null) parts.push(`x${width}`);
  if (speedGts !== null) parts.push(`(${speedGts} GT/s)`);
  return parts.join(' ');
}

export function formatTemperature(celsius: NonNullable<unknown>): string {
  return `${Number(celsius).toFixed(1)} °C`;
}

export function formatTransferRate(mts: number): string {
  return `${mts} MT/s`;
}

export function formatChipset(device: ChipsetDevice): string {
  const hex = (value: number) => value.toString(16).toUpperCase().padStart(4, '0');
  const label = device.name ?? `${hex(device.vendorId)}:${hex(device.deviceId)}`;
  const revision = device.revision.toString(16).toUpperCase().padStart(2, '0');
  return `${label} (rev. ${revision})`;
}

/** Derivado do clock efetivo e do BCLK informado; o BCLK real exige driver. */
export function formatMultiplier(value: number): string {
  return `≈ ${value.toFixed(1)}x`;
}

export function summarizeHybrid(info: HybridInfo): string {
  return `${info.performanceCores}P + ${info.efficientCores}E`;
}
