import { describe, expect, it } from 'vitest';

import {
  benchEntry,
  BOARD_SERIAL,
  cpu,
  graphics,
  mainboard,
  memory,
  os,
} from '@/shared/report/__tests__/fixtures';
import { buildShareUrl, encodeReportPayload } from '@/shared/share/codec';
import {
  buildShareReport,
  defaultShareOptions,
  parseSharedReport,
  serializeReport,
  type ShareOptions,
} from '@/shared/share/share';
import { describeReport, openReportLink } from '@/shared/share/view';

const t = (key: string, params?: Record<string, unknown>) =>
  params ? `${key}${JSON.stringify(params)}` : key;

function view(options: ShareOptions = defaultShareOptions()) {
  const report = buildShareReport(
    {
      data: { os, cpu, mainboard, memory, graphics, bench: benchEntry() },
      errors: [],
      appVersion: '0.7.0',
      locale: 'pt-BR',
      now: new Date('2026-11-29T10:00:00Z'),
    },
    options,
  );
  return { report, view: parseSharedReport(serializeReport(report)) };
}

describe('describeReport', () => {
  it('lista só as seções presentes, na ordem do relatório', () => {
    const options = defaultShareOptions();
    options.sections.graphics = false;
    const sections = describeReport(view(options).view, t).map((s) => s.section);
    expect(sections).toEqual(['os', 'cpu', 'mainboard', 'memory', 'bench']);
  });

  it('formata valores legíveis e omite campos vazios', () => {
    const cpuRows = describeReport(view().view, t).find((s) => s.section === 'cpu')!.groups[0]!
      .rows;
    expect(cpuRows).toContainEqual({ key: 'share.fields.name', value: cpu.name });
    expect(cpuRows).toContainEqual({ key: 'share.fields.coresThreads', value: '8 / 16' });
    expect(cpuRows).toContainEqual({ key: 'share.fields.maxClock', value: '4.70 GHz' });
    expect(cpuRows).toContainEqual({ key: 'share.fields.l3', value: '32 MB' });
    expect(cpuRows.every((row) => row.value !== '')).toBe(true);
  });

  it('mostra o serial só quando ele está no relatório', () => {
    expect(JSON.stringify(describeReport(view().view, t))).not.toContain(BOARD_SERIAL);
    const shown = view({ ...defaultShareOptions(), includeIdentifiers: true }).view;
    expect(JSON.stringify(describeReport(shown, t))).toContain(BOARD_SERIAL);
  });

  it('um grupo por módulo de memória, por adaptador e por carga do bench', () => {
    const sections = describeReport(view().view, t);
    const titles = (id: string) =>
      sections.find((s) => s.section === id)!.groups.map((g) => g.title);
    expect(titles('memory')).toEqual([null, 'DIMM_A2', 'DIMM_B2']);
    expect(titles('graphics')).toEqual(['NVIDIA GeForce RTX 3070']);
    expect(titles('bench')).toEqual([
      null,
      'bench.workloads.sha256',
      'bench.workloads.aes256',
      'bench.workloads.prime',
    ]);
  });
});

describe('openReportLink', () => {
  it('abre um link gerado pelo app', async () => {
    const { report, view: expected } = view();
    const url = buildShareUrl(await encodeReportPayload(serializeReport(report)));
    expect(await openReportLink(url)).toEqual({ ok: true, report: expected });
  });

  it('devolve um código de erro em vez de lançar', async () => {
    expect(await openReportLink('https://exemplo.com/sem-fragmento')).toEqual({
      ok: false,
      code: 'format',
    });
    const notReport = buildShareUrl(await encodeReportPayload('{"format":"outra-coisa"}'));
    expect(await openReportLink(notReport)).toEqual({ ok: false, code: 'invalid' });
  });

  it('HTML e script num link chegam à visualização como texto puro', async () => {
    const { report } = view();
    const evil = '<img src=x onerror=alert(1)><script>alert(2)</script>';
    const raw = JSON.parse(serializeReport(report));
    raw.cpu.name = evil;
    raw.memory.modules[0].partNumber = evil;
    const url = buildShareUrl(await encodeReportPayload(JSON.stringify(raw)));

    const opened = await openReportLink(url);
    expect(opened.ok).toBe(true);
    if (!opened.ok) return;
    const rows = describeReport(opened.report, t).flatMap((s) => s.groups.flatMap((g) => g.rows));
    expect(rows.filter((r) => r.value === evil)).toHaveLength(2);
  });
});
