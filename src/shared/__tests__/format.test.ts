import { describe, expect, it } from 'vitest';

import {
  formatChipset,
  formatMultiplier,
  formatPcieLink,
  formatTransferRate,
  summarizeHybrid,
} from '@/shared/format';

describe('formatPcieLink', () => {
  it('mostra versão, lanes e taxa de transferência', () => {
    expect(formatPcieLink(4, 16, 16)).toBe('PCIe 4.0 x16 (16 GT/s)');
    expect(formatPcieLink(5, 4, 32)).toBe('PCIe 5.0 x4 (32 GT/s)');
  });

  it('omite o que não foi informado', () => {
    expect(formatPcieLink(null, 16, null)).toBe('PCIe x16');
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
