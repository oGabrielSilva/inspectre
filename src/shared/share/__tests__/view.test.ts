import { describe, expect, it } from 'vitest';

import { buildShareUrl, encodeReportPayload } from '@/shared/share/codec';
import { buildReport, defaultShareOptions, serializeReport } from '@/shared/share/report';
import type { SharedBench } from '@/shared/share/schema';
import { compareBench, describeReport, formatRatio, openReportLink } from '@/shared/share/view';

import { BOARD_SERIAL, sources } from './fixtures';

const meta = { appVersion: '0.7.0', createdOn: '2026-11-28' };
const t = (key: string, params?: Record<string, unknown>) =>
  params ? `${key}${JSON.stringify(params)}` : key;

describe('describeReport', () => {
  it('lista só as seções presentes, na ordem do app', () => {
    const options = defaultShareOptions();
    options.sections.graphics = false;
    const view = describeReport(buildReport(sources, options, meta), t);
    expect(view.map((s) => s.section)).toEqual(['cpu', 'mainboard', 'memory', 'bench']);
  });

  it('formata valores legíveis e omite campos vazios', () => {
    const view = describeReport(buildReport(sources, defaultShareOptions(), meta), t);
    const cpu = view.find((s) => s.section === 'cpu')!.groups[0]!.rows;
    expect(cpu).toContainEqual({ key: 'share.fields.name', value: sources.cpu.name });
    expect(cpu).toContainEqual({ key: 'share.fields.coresThreads', value: '8 / 16' });
    expect(cpu).toContainEqual({ key: 'share.fields.maxClock', value: '4.50 GHz' });
    expect(cpu).toContainEqual({ key: 'share.fields.l3', value: '96 MB' });
    expect(cpu.every((row) => row.value !== '')).toBe(true);
  });

  it('mostra o serial só quando ele está no relatório', () => {
    const hidden = describeReport(buildReport(sources, defaultShareOptions(), meta), t);
    expect(JSON.stringify(hidden)).not.toContain(BOARD_SERIAL);

    const shown = describeReport(
      buildReport(sources, { ...defaultShareOptions(), includeSerials: true }, meta),
      t,
    );
    expect(JSON.stringify(shown)).toContain(BOARD_SERIAL);
  });

  it('um grupo por módulo de memória e por adaptador de vídeo', () => {
    const view = describeReport(buildReport(sources, defaultShareOptions(), meta), t);
    const memory = view.find((s) => s.section === 'memory')!;
    expect(memory.groups.map((g) => g.title)).toEqual([null, 'DIMM_A2']);
    const graphics = view.find((s) => s.section === 'graphics')!;
    expect(graphics.groups[0]!.title).toBe('NVIDIA GeForce RTX 3070');
  });
});

describe('compareBench', () => {
  const mine = buildReport(sources, defaultShareOptions(), meta).bench!;

  function scaled(factor: number): SharedBench {
    return {
      ...mine,
      workloads: mine.workloads.map((w) => ({
        ...w,
        singleThread: w.singleThread * factor,
        multiThread: w.multiThread * factor,
      })),
    };
  }

  it('compara cada carga em 1 thread e multi-thread', () => {
    const rows = compareBench(mine, scaled(0.5));
    expect(rows).toHaveLength(6);
    expect(rows[0]).toMatchObject({ id: 'sha256', mode: 'singleThread', ratio: 2 });
    expect(rows.every((r) => r.ratio === 2)).toBe(true);
  });

  it('pula cargas de unidade diferente ou ausentes no outro relatório', () => {
    const other = scaled(1);
    other.workloads = other.workloads
      .filter((w) => w.id !== 'prime')
      .map((w) => (w.id === 'aes256' ? { ...w, unit: 'ops/s' } : w));
    expect(compareBench(mine, other).map((r) => r.id)).toEqual(['sha256', 'sha256']);
  });

  it('não divide por zero', () => {
    expect(compareBench(mine, scaled(0)).every((r) => r.ratio === null)).toBe(true);
  });
});

describe('openReportLink', () => {
  it('abre um link gerado pelo app', async () => {
    const report = buildReport(sources, defaultShareOptions(), meta);
    const url = buildShareUrl(await encodeReportPayload(serializeReport(report)));
    expect(await openReportLink(url)).toEqual({ ok: true, report });
  });

  it('devolve um código de erro em vez de lançar', async () => {
    expect(await openReportLink('https://exemplo.com/sem-fragmento')).toEqual({
      ok: false,
      code: 'format',
    });
    const notReport = buildShareUrl(await encodeReportPayload('{"schema":"outra-coisa"}'));
    expect(await openReportLink(notReport)).toEqual({ ok: false, code: 'invalid' });
  });
});

describe('formatRatio', () => {
  it('mostra a diferença em porcentagem com sinal', () => {
    expect(formatRatio(1.234)).toBe('+23%');
    expect(formatRatio(0.5)).toBe('-50%');
    expect(formatRatio(1)).toBe('0%');
    expect(formatRatio(null)).toBe('');
  });
});
