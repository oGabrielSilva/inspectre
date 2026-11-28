import { describe, expect, it } from 'vitest';

import { decodeReportPayload, encodeReportPayload } from '@/shared/share/codec';
import {
  buildReport,
  defaultShareOptions,
  parseReport,
  ReportFormatError,
  serializeReport,
  toSharedBench,
} from '@/shared/share/report';
import { REPORT_SCHEMA } from '@/shared/share/schema';

import { BOARD_SERIAL, MODULE_SERIAL, sources } from './fixtures';

const meta = { appVersion: '0.7.0', createdOn: '2026-11-28' };

describe('buildReport', () => {
  it('por padrão não leva nenhum número de série, nem como campo vazio', () => {
    const report = buildReport(sources, defaultShareOptions(), meta);
    const json = serializeReport(report);

    expect(json).not.toContain(BOARD_SERIAL);
    expect(json).not.toContain(MODULE_SERIAL);
    expect(json).not.toContain('serial');
  });

  it('leva os seriais só quando o usuário liga a chave', () => {
    const report = buildReport(sources, { ...defaultShareOptions(), includeSerials: true }, meta);

    expect(report.mainboard?.serial).toBe(BOARD_SERIAL);
    expect(report.memory?.modules[0]?.serial).toBe(MODULE_SERIAL);
  });

  it('deixa de fora dados que identificam a máquina e não servem para comparar', () => {
    const json = serializeReport(buildReport(sources, defaultShareOptions(), meta));

    expect(json).not.toContain('bootTime');
    expect(json).not.toContain('subsys');
    expect(json).not.toContain('2560');
    expect(json).not.toContain('Default string');
  });

  it('cada seção desligada vira null', () => {
    const options = defaultShareOptions();
    options.sections.memory = false;
    options.sections.bench = false;
    const report = buildReport(sources, options, meta);

    expect(report.memory).toBeNull();
    expect(report.bench).toBeNull();
    expect(report.cpu?.name).toBe(sources.cpu.name);
  });

  it('seção sem dado carregado também vira null', () => {
    const report = buildReport({ ...sources, bench: null }, defaultShareOptions(), meta);
    expect(report.bench).toBeNull();
  });

  it('marca o formato e a data sem hora', () => {
    const report = buildReport(sources, defaultShareOptions(), meta);
    expect(report.schema).toBe(REPORT_SCHEMA);
    expect(report.createdOn).toBe('2026-11-28');
  });

  it('converte o bench local sozinho, para comparar sem montar o relatório', () => {
    expect(toSharedBench(sources.bench)).toEqual(
      buildReport(sources, defaultShareOptions(), meta).bench,
    );
  });

  it('o bench guarda vazão de 1 thread e multi-thread de cada carga', () => {
    const report = buildReport(sources, defaultShareOptions(), meta);
    expect(report.bench?.workloads.map((w) => w.id)).toEqual(['sha256', 'aes256', 'prime']);
    expect(report.bench?.workloads[0]).toMatchObject({
      unit: 'B/s',
      singleThread: 1_000_000_000,
      multiThread: 8_000_000_000,
      threads: 16,
    });
  });
});

describe('o que aparece na prévia é o que vai no link', () => {
  it('o link decodificado é byte a byte o texto da prévia', async () => {
    const preview = serializeReport(buildReport(sources, defaultShareOptions(), meta));
    const decoded = await decodeReportPayload(await encodeReportPayload(preview));
    expect(decoded).toBe(preview);
  });
});

describe('parseReport', () => {
  const valid = () => buildReport(sources, defaultShareOptions(), meta);

  it('aceita o que o app gera, com e sem seriais', () => {
    expect(parseReport(serializeReport(valid()))).toEqual(valid());
    const withSerials = buildReport(
      sources,
      { ...defaultShareOptions(), includeSerials: true },
      meta,
    );
    expect(parseReport(serializeReport(withSerials))).toEqual(withSerials);
  });

  it('recusa JSON inválido e formato de outra versão', () => {
    expect(() => parseReport('{')).toThrow(ReportFormatError);
    expect(() => parseReport(JSON.stringify({ ...valid(), schema: 'inspectre.report/2' }))).toThrow(
      ReportFormatError,
    );
  });

  it('recusa tipos errados em qualquer seção', () => {
    const bad = valid() as unknown as Record<string, Record<string, unknown>>;
    bad.cpu.cores = 'oito';
    expect(() => parseReport(JSON.stringify(bad))).toThrow(ReportFormatError);

    const badBench = valid() as unknown as { bench: { workloads: Array<{ id: string }> } };
    badBench.bench.workloads[0]!.id = 'mineracao';
    expect(() => parseReport(JSON.stringify(badBench))).toThrow(ReportFormatError);
  });

  it('recusa números não finitos ou negativos onde não cabem', () => {
    const bad = valid() as unknown as { memory: { totalBytes: number } };
    bad.memory.totalBytes = -1;
    expect(() => parseReport(JSON.stringify(bad))).toThrow(ReportFormatError);
  });

  it('recusa textos e listas longos demais', () => {
    const bad = valid() as unknown as { cpu: { name: string; instructionSets: string[] } };
    bad.cpu.name = 'x'.repeat(10_000);
    expect(() => parseReport(JSON.stringify(bad))).toThrow(ReportFormatError);

    const many = valid() as unknown as { cpu: { instructionSets: string[] } };
    many.cpu.instructionSets = Array.from({ length: 1000 }, (_, i) => `I${i}`);
    expect(() => parseReport(JSON.stringify(many))).toThrow(ReportFormatError);
  });

  it('ignora campos extras sem levá-los adiante', () => {
    const extra = { ...valid(), hostname: 'PC-DO-FULANO' };
    const parsed = parseReport(JSON.stringify(extra));
    expect(JSON.stringify(parsed)).not.toContain('PC-DO-FULANO');
  });
});
