import { describe, expect, it } from 'vitest';

import { compareBench, summarizeReport } from '@/shared/bench/compare';
import { benchEntry } from '@/shared/report/__tests__/fixtures';

describe('summarizeReport', () => {
  it('extrai a vazão single e multi de cada carga', () => {
    const summary = summarizeReport(benchEntry().report);
    expect(summary.benchVersion).toBe(1);
    expect(summary.results.sha256).toEqual({ single: 2e9, multi: 16e9 });
    expect(summary.results.prime).toEqual({ single: 5e8, multi: 4e9 });
  });
});

describe('compareBench', () => {
  it('calcula a diferença percentual por carga e modo', () => {
    const current = summarizeReport(benchEntry('b', 1.1).report);
    const baseline = summarizeReport(benchEntry('a', 1).report);
    const comparison = compareBench(current, baseline);

    expect(comparison.comparable).toBe(true);
    expect(comparison.workloads.sha256.single.current).toBeCloseTo(2.2e9);
    expect(comparison.workloads.sha256.single.baseline).toBe(2e9);
    expect(comparison.workloads.sha256.single.percent).toBeCloseTo(10);
    expect(comparison.workloads.aes256.multi.percent).toBeCloseTo(10);
  });

  it('resume com a média geométrica das razões', () => {
    const current = summarizeReport(benchEntry('b').report);
    const baseline = summarizeReport(benchEntry('a').report);
    current.results.sha256.single *= 2;
    current.results.aes256.single *= 0.5;
    const comparison = compareBench(current, baseline);
    expect(comparison.overall.single).toBeCloseTo(0);
    expect(comparison.overall.multi).toBeCloseTo(0);
  });

  it('mais lento dá percentual negativo', () => {
    const current = summarizeReport(benchEntry('b', 0.75).report);
    const baseline = summarizeReport(benchEntry('a').report);
    expect(compareBench(current, baseline).overall.multi).toBeCloseTo(-25);
  });

  it('marca como não comparável quando a versão do bench muda', () => {
    const current = summarizeReport(benchEntry('b').report);
    const baseline = { ...summarizeReport(benchEntry('a').report), benchVersion: 2 };
    expect(compareBench(current, baseline).comparable).toBe(false);
  });

  it('não divide por zero', () => {
    const current = summarizeReport(benchEntry('b').report);
    const baseline = summarizeReport(benchEntry('a').report);
    baseline.results.prime.single = 0;
    const comparison = compareBench(current, baseline);
    expect(comparison.workloads.prime.single.percent).toBeNull();
    expect(Number.isFinite(comparison.overall.single ?? NaN)).toBe(true);
  });
});
