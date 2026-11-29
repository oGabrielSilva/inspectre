import { describe, expect, it } from 'vitest';

import {
  formatChipset,
  formatMultiplier,
  formatPcieLink,
  formatPercent,
  formatTransferRate,
  summarizeHybrid,
} from '@/shared/format';

describe('formatPercent', () => {
  it('mostra o sinal e uma casa decimal', () => {
    expect(formatPercent(10)).toBe('+10.0%');
    expect(formatPercent(-25.04)).toBe('-25.0%');
  });

  it('zero e quase zero não ganham sinal', () => {
    expect(formatPercent(0)).toBe('0.0%');
    expect(formatPercent(-0.01)).toBe('0.0%');
  });

  it('nulo vira o texto de indisponível', () => {
    expect(formatPercent(null, 'N/A')).toBe('N/A');
  });
});

describe('formatPcieLink', () => {
  it('mostra geração, largura e taxa', () => {
    expect(formatPcieLink(4, 16, 16)).toBe('PCIe 4.0 x16 (16 GT/s)');
    expect(formatPcieLink(1, 16, 2.5)).toBe('PCIe 1.0 x16 (2.5 GT/s)');
  });

  it('omite o que o sysfs não informou', () => {
    expect(formatPcieLink(null, 8, null)).toBe('PCIe x8');
    expect(formatPcieLink(3, null, 8)).toBe('PCIe 3.0 (8 GT/s)');
    expect(formatPcieLink(null, null, null)).toBeNull();
  });
});

describe('formatTransferRate', () => {
  it('usa MT/s, a unidade real da velocidade DDR', () => {
    expect(formatTransferRate(4800)).toBe('4800 MT/s');
  });
});

describe('formatChipset', () => {
  it('junta nome e revisão e cai para os IDs sem nome', () => {
    expect(
      formatChipset({
        vendor: 'Advanced Micro Devices, Inc. [AMD]',
        name: 'FCH LPC Bridge',
        vendorId: 0x1022,
        deviceId: 0x790e,
        revision: 0x51,
      }),
    ).toBe('FCH LPC Bridge (rev. 51)');
    expect(
      formatChipset({ vendor: null, name: null, vendorId: 0x8086, deviceId: 0x7a04, revision: 0 }),
    ).toBe('8086:7A04 (rev. 00)');
  });
});

describe('formatMultiplier', () => {
  it('marca o valor como aproximado', () => {
    expect(formatMultiplier(46.3)).toBe('≈ 46.3x');
    expect(formatMultiplier(42)).toBe('≈ 42.0x');
  });
});

describe('summarizeHybrid', () => {
  it('resume núcleos P e E', () => {
    expect(
      summarizeHybrid({
        performanceCores: 6,
        efficientCores: 8,
        performanceThreads: 12,
        efficientThreads: 8,
        kindsPerThread: [],
      }),
    ).toBe('6P + 8E');
  });
});
