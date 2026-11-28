import { describe, expect, it } from 'vitest';

import { formatPcieLink } from '@/shared/format';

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
