import { describe, expect, it } from 'vitest';

import { formatPcieLink, formatPercent } from '@/shared/format';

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
