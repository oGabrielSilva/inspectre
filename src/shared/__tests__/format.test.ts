import { describe, expect, it } from 'vitest';

import { formatPercent } from '@/shared/format';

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
