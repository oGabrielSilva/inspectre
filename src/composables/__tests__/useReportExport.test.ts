import { beforeEach, describe, expect, it, vi } from 'vitest';

import {
  benchEntry,
  BOARD_SERIAL,
  cpu,
  graphics,
  mainboard,
  memory,
  os,
} from '@/shared/report/__tests__/fixtures';

const invoke = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: vi.fn(async () => '0.4.0') }));

const t = (key: string) => `[${key}]`;

function backend(overrides: Record<string, () => unknown> = {}) {
  const handlers: Record<string, () => unknown> = {
    os_info: () => os,
    cpu_info: () => cpu,
    mainboard_info: () => mainboard,
    memory_info: () => memory,
    graphics_info: () => graphics,
    bench_history: () => [benchEntry('novo'), benchEntry('velho')],
    save_report: () => 'C:/Users/x/Documents/Inspectre/r.json',
    ...overrides,
  };
  invoke.mockImplementation(async (command: string) => {
    const handler = handlers[command];
    if (!handler) throw new Error(`comando inesperado ${command}`);
    return handler();
  });
}

function savedCall() {
  const call = invoke.mock.calls.find(([command]) => command === 'save_report');
  return call?.[1] as { format: string; contents: string; fileStem: string; filterName: string };
}

describe('useReportExport', () => {
  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
  });

  it('coleta tudo, oculta seriais e manda salvar no formato pedido', async () => {
    backend();
    const { useReportExport } = await import('@/composables/useReportExport');
    const result = await useReportExport().exportReport({
      format: 'json',
      includeIdentifiers: false,
      locale: 'pt-BR',
      t,
    });

    expect(result.path).toBe('C:/Users/x/Documents/Inspectre/r.json');
    expect(result.errors).toEqual([]);
    const { format, contents } = savedCall();
    expect(format).toBe('json');
    const report = JSON.parse(contents);
    expect(report.generator.version).toBe('0.4.0');
    expect(report.mainboard.serial).toBeNull();
    expect(contents).not.toContain(BOARD_SERIAL);
    expect(report.bench.id).toBe('novo');
  });

  it('manda o nome do arquivo e o filtro do diálogo no idioma da interface', async () => {
    backend();
    const { useReportExport } = await import('@/composables/useReportExport');
    await useReportExport().exportReport({
      format: 'txt',
      includeIdentifiers: false,
      locale: 'en',
      t,
    });
    expect(savedCall().fileStem).toBe('[report.export.fileStem]');
    expect(savedCall().filterName).toBe('[report.export.formats.txt]');
  });

  it('segue sem a seção que falhou e informa qual foi', async () => {
    backend({
      cpu_info: () => {
        throw { code: 'wmi', details: { message: 'x' } };
      },
      bench_history: () => [],
    });
    const { useReportExport } = await import('@/composables/useReportExport');
    const result = await useReportExport().exportReport({
      format: 'txt',
      includeIdentifiers: true,
      locale: 'en',
      t,
    });

    expect(result.errors).toEqual([{ section: 'cpu', code: 'wmi' }]);
    expect(savedCall().format).toBe('txt');
    expect(savedCall().contents).toContain(BOARD_SERIAL);
  });

  it('devolve path nulo quando o usuário cancela o diálogo', async () => {
    backend({ save_report: () => null });
    const { useReportExport } = await import('@/composables/useReportExport');
    const result = await useReportExport().exportReport({
      format: 'html',
      includeIdentifiers: false,
      locale: 'pt-BR',
      t,
    });
    expect(result.path).toBeNull();
  });

  it('não exporta duas vezes ao mesmo tempo', async () => {
    let release!: (value: unknown) => void;
    backend({ save_report: () => new Promise((resolve) => (release = resolve)) });
    const { useReportExport } = await import('@/composables/useReportExport');
    const exporter = useReportExport();
    const options = { format: 'txt' as const, includeIdentifiers: false, locale: 'pt-BR', t };

    const first = exporter.exportReport(options);
    await vi.waitFor(() => expect(exporter.exporting.value).toBe(true));
    await expect(exporter.exportReport(options)).resolves.toEqual({ path: null, errors: [] });
    release('C:/r.txt');
    await expect(first).resolves.toMatchObject({ path: 'C:/r.txt' });
    expect(exporter.exporting.value).toBe(false);
  });
});
