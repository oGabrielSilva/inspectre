import type { BenchReport } from '@/shared/generated/BenchReport';

export const WORKLOADS = ['sha256', 'aes256', 'prime'] as const;

export type WorkloadKey = (typeof WORKLOADS)[number];

export type ThroughputPair = { single: number; multi: number };

/** Forma mínima de um resultado: vale para o histórico e para a referência. */
export type BenchSummary = {
  benchVersion: number;
  results: Record<WorkloadKey, ThroughputPair>;
};

export type Delta = {
  current: number;
  baseline: number;
  /** Diferença percentual sobre a base; `null` quando a base é zero. */
  percent: number | null;
};

export type BenchComparison = {
  /** Falso quando as versões do bench diferem: os números não medem a mesma coisa. */
  comparable: boolean;
  workloads: Record<WorkloadKey, { single: Delta; multi: Delta }>;
  /** Média geométrica das razões das três cargas, em percentual. */
  overall: { single: number | null; multi: number | null };
};

export function summarizeReport(report: BenchReport): BenchSummary {
  const pair = (key: WorkloadKey): ThroughputPair => ({
    single: report[key].singleThread.throughput,
    multi: report[key].multiThread.throughput,
  });
  return {
    benchVersion: report.benchVersion,
    results: { sha256: pair('sha256'), aes256: pair('aes256'), prime: pair('prime') },
  };
}

function ratio(current: number, baseline: number): number | null {
  if (!(baseline > 0) || !Number.isFinite(current)) return null;
  return current / baseline;
}

function toPercent(value: number | null): number | null {
  return value === null ? null : (value - 1) * 100;
}

function geometricMean(values: Array<number | null>): number | null {
  const valid = values.filter((v): v is number => v !== null && v > 0);
  if (!valid.length) return null;
  return Math.exp(valid.reduce((sum, v) => sum + Math.log(v), 0) / valid.length);
}

export function compareBench(current: BenchSummary, baseline: BenchSummary): BenchComparison {
  const delta = (key: WorkloadKey, mode: keyof ThroughputPair): Delta => {
    const now = current.results[key][mode];
    const base = baseline.results[key][mode];
    return { current: now, baseline: base, percent: toPercent(ratio(now, base)) };
  };
  const workloads = Object.fromEntries(
    WORKLOADS.map((key) => [key, { single: delta(key, 'single'), multi: delta(key, 'multi') }]),
  ) as BenchComparison['workloads'];
  const overall = (mode: keyof ThroughputPair) =>
    toPercent(
      geometricMean(
        WORKLOADS.map((key) => ratio(current.results[key][mode], baseline.results[key][mode])),
      ),
    );
  return {
    comparable: current.benchVersion === baseline.benchVersion,
    workloads,
    overall: { single: overall('single'), multi: overall('multi') },
  };
}
