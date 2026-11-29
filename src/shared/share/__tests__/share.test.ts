import { describe, expect, it } from 'vitest';

import { REPORT_FORMAT, REPORT_FORMAT_VERSION } from '@/shared/report/build';
import {
  benchEntry,
  BOARD_SERIAL,
  cpu,
  DIMM_SERIAL,
  graphics,
  HOSTNAME,
  mainboard,
  memory,
  os,
} from '@/shared/report/__tests__/fixtures';
import { decodeReportPayload, encodeReportPayload } from '@/shared/share/codec';
import {
  buildShareReport,
  defaultShareOptions,
  parseSharedReport,
  SharedReportError,
  serializeReport,
  type ShareInput,
} from '@/shared/share/share';

const input = (): ShareInput => ({
  data: { os, cpu, mainboard, memory, graphics, bench: benchEntry() },
  errors: [],
  appVersion: '0.7.0',
  locale: 'pt-BR',
  now: new Date('2026-11-29T10:00:00Z'),
});

describe('buildShareReport', () => {
  it('gera o mesmo formato inspectre-report da exportação', () => {
    const report = buildShareReport(input(), defaultShareOptions());
    expect(report.format).toBe(REPORT_FORMAT);
    expect(report.formatVersion).toBe(REPORT_FORMAT_VERSION);
    expect(report.generator).toEqual({ name: 'Inspectre', version: '0.7.0' });
  });

  it('por padrão oculta seriais e o nome da máquina', () => {
    const report = buildShareReport(input(), defaultShareOptions());
    const json = serializeReport(report);
    expect(json).not.toContain(BOARD_SERIAL);
    expect(json).not.toContain(DIMM_SERIAL);
    expect(json).not.toContain(HOSTNAME);
    expect(report.privacy).toEqual({
      identifiersIncluded: false,
      redactedFields: [
        'os.hostname',
        'cpu.bootTimeSec',
        'mainboard.serial',
        'memory.modules[0].serial',
      ],
    });
  });

  it('o link leva os dados da v0.3 e nenhum deles conta como identificador', async () => {
    const report = buildShareReport(input(), defaultShareOptions());
    const preview = serializeReport(report);
    const decoded = JSON.parse(await decodeReportPayload(await encodeReportPayload(preview)));

    expect(decoded.cpu.hybrid.efficientCores).toBe(8);
    expect(decoded.mainboard.chipset.southbridge.name).toBe('FCH LPC Bridge');
    expect(decoded.memory.dramFrequencyMhz).toBe(1600);
    expect(decoded.memory.modules[0].rank).toBe(2);
    expect(decoded.graphics.adapters[0].pcieLink.maxGeneration).toBe(4);
    expect(decoded.graphics.adapters[0].nvidia.vbiosVersion).toBe('94.04.25.00.6B');
    expect(decoded.privacy.redactedFields).toHaveLength(4);
    for (const secret of [BOARD_SERIAL, DIMM_SERIAL, HOSTNAME]) {
      expect(JSON.stringify(decoded)).not.toContain(secret);
    }
  });

  it('por padrão o link não leva o horário de boot', async () => {
    const report = buildShareReport(input(), defaultShareOptions());
    expect(report.cpu?.bootTimeSec ?? null).toBeNull();
    expect(report.privacy.redactedFields).toContain('cpu.bootTimeSec');

    const preview = serializeReport(report);
    const decoded = await decodeReportPayload(await encodeReportPayload(preview));
    expect(decoded).not.toContain(String(cpu.bootTimeSec));
    expect(JSON.parse(decoded).cpu.bootTimeSec).toBeNull();
  });

  it('inclui os identificadores só com a chave ligada', () => {
    const report = buildShareReport(input(), {
      ...defaultShareOptions(),
      includeIdentifiers: true,
    });
    expect(report.mainboard?.serial).toBe(BOARD_SERIAL);
    expect(report.privacy.identifiersIncluded).toBe(true);
  });

  it('seção desligada vira null e some da lista de erros', () => {
    const options = defaultShareOptions();
    options.sections.memory = false;
    options.sections.os = false;
    const base = input();
    base.errors = [
      { section: 'os', code: 'internal' },
      { section: 'graphics', code: 'wmi' },
    ];
    const report = buildShareReport(base, options);
    expect(report.memory).toBeNull();
    expect(report.os).toBeNull();
    expect(report.errors).toEqual([{ section: 'graphics', code: 'wmi' }]);
    expect(JSON.stringify(report.privacy.redactedFields)).not.toContain('memory');
  });

  it('o link decodificado é byte a byte o texto da prévia', async () => {
    const preview = serializeReport(buildShareReport(input(), defaultShareOptions()));
    expect(await decodeReportPayload(await encodeReportPayload(preview))).toBe(preview);
  });
});

describe('parseSharedReport', () => {
  const json = (mutate?: (raw: Record<string, unknown>) => void) => {
    const raw = JSON.parse(serializeReport(buildShareReport(input(), defaultShareOptions())));
    mutate?.(raw);
    return JSON.stringify(raw);
  };

  it('lê o relatório e expõe só o que a visualização usa', () => {
    const view = parseSharedReport(json());
    expect(view.appVersion).toBe('0.7.0');
    expect(view.generatedOn).toBe('2026-11-29');
    expect(view.identifiersIncluded).toBe(false);
    expect(view.cpu?.name).toBe(cpu.name);
    expect(view.cpu?.cacheKb.l3).toBe(32768);
    expect(view.mainboard?.serial).toBeNull();
    expect(view.memory?.modules).toHaveLength(2);
    expect(view.graphics?.adapters[0]?.name).toBe('NVIDIA GeForce RTX 3070');
    expect(view.os).toEqual({
      name: 'Windows',
      longVersion: 'Windows 11 Pro',
      kernelVersion: '26300',
      arch: 'x86_64',
      hostname: null,
    });
    expect(view.bench).toMatchObject({
      cpuName: cpu.name,
      summary: { benchVersion: 1, results: { sha256: { single: 2e9, multi: 16e9 } } },
      threads: 16,
    });
  });

  it('não leva adiante campos que a visualização não usa', () => {
    const view = parseSharedReport(json((raw) => (raw.extra = 'PC-DO-FULANO')));
    expect(JSON.stringify(view)).not.toContain('PC-DO-FULANO');
    expect(JSON.stringify(view)).not.toContain('bootTime');
  });

  it('aceita seções nulas', () => {
    const view = parseSharedReport(
      json((raw) => {
        for (const key of ['os', 'cpu', 'mainboard', 'memory', 'graphics', 'bench'])
          raw[key] = null;
      }),
    );
    expect(view.cpu).toBeNull();
    expect(view.bench).toBeNull();
  });

  it('recusa JSON inválido, outro formato ou versão futura', () => {
    expect(() => parseSharedReport('{')).toThrow(SharedReportError);
    expect(() => parseSharedReport(json((raw) => (raw.format = 'outro')))).toThrow(
      SharedReportError,
    );
    expect(() => parseSharedReport(json((raw) => (raw.formatVersion = 2)))).toThrow(
      SharedReportError,
    );
  });

  it('recusa tipos errados, números negativos e textos longos', () => {
    expect(() =>
      parseSharedReport(json((raw) => ((raw.cpu as Record<string, unknown>).cores = 'oito'))),
    ).toThrow(SharedReportError);
    expect(() =>
      parseSharedReport(json((raw) => ((raw.memory as Record<string, unknown>).totalBytes = -1))),
    ).toThrow(SharedReportError);
    expect(() =>
      parseSharedReport(
        json((raw) => ((raw.cpu as Record<string, unknown>).name = 'x'.repeat(10_000))),
      ),
    ).toThrow(SharedReportError);
    expect(() =>
      parseSharedReport(
        json(
          (raw) =>
            ((raw.cpu as Record<string, unknown>).instructionSets = Array.from(
              { length: 1000 },
              (_, i) => `I${i}`,
            )),
        ),
      ),
    ).toThrow(SharedReportError);
  });

  it('exige inteiros nas contagens e recusa números extremos', () => {
    const cpuField = (key: string, value: unknown) =>
      json((raw) => ((raw.cpu as Record<string, unknown>)[key] = value));
    expect(() => parseSharedReport(cpuField('cores', 8.5))).toThrow(SharedReportError);
    expect(() => parseSharedReport(cpuField('threads', 1e9))).toThrow(SharedReportError);
    expect(() => parseSharedReport(cpuField('maxClockMhz', 1e12))).toThrow(SharedReportError);
    expect(() =>
      parseSharedReport(
        json((raw) => ((raw.memory as Record<string, unknown>).totalBytes = 1e300)),
      ),
    ).toThrow(SharedReportError);
  });

  it('bench de versão futura ou com cargas desconhecidas só some, o resto abre', () => {
    const future = parseSharedReport(
      json((raw) => {
        const bench = raw.bench as { report: Record<string, unknown> };
        bench.report = { benchVersion: 2, novaCarga: { singleThread: {}, multiThread: {} } };
      }),
    );
    expect(future.bench).toBeNull();
    expect(future.cpu?.name).toBe(cpu.name);

    const huge = parseSharedReport(
      json((raw) => {
        const bench = raw.bench as { report: { sha256: { singleThread: { throughput: number } } } };
        bench.report.sha256.singleThread.throughput = Number.MAX_VALUE;
      }),
    );
    expect(huge.bench).toBeNull();
  });

  it('chaves __proto__ no link não contaminam objetos', () => {
    const malicious = json().replace(
      '"format": "inspectre-report"',
      '"__proto__": { "polluted": true }, "format": "inspectre-report"',
    );
    const view = parseSharedReport(malicious);
    expect(view.cpu?.name).toBe(cpu.name);
    expect(({} as Record<string, unknown>).polluted).toBeUndefined();
    expect(Object.getPrototypeOf(view)).toBe(Object.prototype);
    expect((view as unknown as Record<string, unknown>).polluted).toBeUndefined();
  });
});
