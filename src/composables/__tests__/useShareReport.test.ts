import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { nextTick } from 'vue';

import { BOARD_SERIAL, sources } from '@/shared/share/__tests__/fixtures';
import { decodeReportPayload, extractPayload, VIEWER_URL } from '@/shared/share/codec';

const invoke = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => undefined) }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: vi.fn(async () => '0.7.0') }));

const byCommand: Record<string, unknown> = {
  cpu_info: sources.cpu,
  mainboard_info: sources.mainboard,
  memory_info: sources.memory,
  graphics_info: sources.graphics,
};

describe('useShareReport', () => {
  const fetchSpy = vi.fn();
  const writeText = vi.fn(async () => undefined);

  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
    invoke.mockImplementation(async (command: string) => byCommand[command]);
    writeText.mockClear();
    fetchSpy.mockReset();
    vi.stubGlobal('fetch', fetchSpy);
    vi.stubGlobal('navigator', { clipboard: { writeText } });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  async function loaded() {
    const { useShareReport } = await import('@/composables/useShareReport');
    const share = useShareReport();
    await share.load();
    return share;
  }

  it('carrega os quatro probes locais e não toca a rede', async () => {
    const share = await loaded();
    expect(invoke.mock.calls.map((c) => c[0]).sort()).toEqual([
      'cpu_info',
      'graphics_info',
      'mainboard_info',
      'memory_info',
    ]);
    expect(share.report.value.appVersion).toBe('0.7.0');
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('começa sem seriais e sem link gerado', async () => {
    const share = await loaded();
    expect(share.options.includeSerials).toBe(false);
    expect(share.preview.value).not.toContain(BOARD_SERIAL);
    expect(share.link.value).toBeNull();
    expect(writeText).not.toHaveBeenCalled();
  });

  it('o link gerado contém exatamente o texto da prévia', async () => {
    const share = await loaded();
    const url = await share.generate();
    expect(url.startsWith(`${VIEWER_URL}#v1.`)).toBe(true);
    expect(await decodeReportPayload(extractPayload(url))).toBe(share.preview.value);
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('copiar só põe o link na área de transferência', async () => {
    const share = await loaded();
    await share.generate();
    expect(await share.copy()).toBe(true);
    expect(writeText).toHaveBeenCalledWith(share.link.value);
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('mudar uma opção descarta o link antigo, que não bate mais com a prévia', async () => {
    const share = await loaded();
    await share.generate();
    share.options.includeSerials = true;
    await nextTick();
    expect(share.link.value).toBeNull();
    expect(share.preview.value).toContain(BOARD_SERIAL);
  });

  it('um probe que falha só deixa a seção vazia', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'memory_info') throw { code: 'wmi' };
      return byCommand[command];
    });
    const share = await loaded();
    expect(share.report.value.memory).toBeNull();
    expect(share.report.value.cpu).not.toBeNull();
    expect(share.failed.value).toEqual(['memory']);
  });

  it('usa o último resultado do bench, quando existe', async () => {
    const share = await loaded();
    expect(share.report.value.bench).toBeNull();

    const { useBenchRunner } = await import('@/composables/useBenchRunner');
    useBenchRunner().report.value = sources.bench;
    await nextTick();
    expect(share.report.value.bench?.workloads).toHaveLength(3);
  });
});
