import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { nextTick } from 'vue';

import {
  benchEntry,
  BOARD_SERIAL,
  cpu,
  graphics,
  HOSTNAME,
  mainboard,
  memory,
  os,
} from '@/shared/report/__tests__/fixtures';
import { decodeReportPayload, extractPayload, VIEWER_URL } from '@/shared/share/codec';

const invoke = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: vi.fn(async () => '0.7.0') }));

const byCommand: Record<string, unknown> = {
  os_info: os,
  cpu_info: cpu,
  mainboard_info: mainboard,
  memory_info: memory,
  graphics_info: graphics,
  bench_history: [benchEntry('novo'), benchEntry('antigo', 0.5)],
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
    const share = useShareReport(() => 'pt-BR');
    await share.load();
    return share;
  }

  it('lê só dados locais (probes e histórico do bench) e não toca a rede', async () => {
    const share = await loaded();
    expect(invoke.mock.calls.map((c) => c[0]).sort()).toEqual([
      'bench_history',
      'cpu_info',
      'graphics_info',
      'mainboard_info',
      'memory_info',
      'os_info',
    ]);
    expect(share.report.value?.generator.version).toBe('0.7.0');
    expect(share.report.value?.bench?.id).toBe('novo');
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('começa sem identificadores e sem link gerado', async () => {
    const share = await loaded();
    expect(share.options.includeIdentifiers).toBe(false);
    expect(share.preview.value).not.toContain(BOARD_SERIAL);
    expect(share.preview.value).not.toContain(HOSTNAME);
    expect(share.link.value).toBeNull();
    expect(writeText).not.toHaveBeenCalled();
  });

  it('o link gerado contém exatamente o texto da prévia', async () => {
    const share = await loaded();
    const url = (await share.generate())!;
    expect(url.startsWith(`${VIEWER_URL}#v1.`)).toBe(true);
    expect(await decodeReportPayload(extractPayload(url))).toBe(share.preview.value);
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('a prévia não muda sozinha: a hora fica fixa desde a leitura', async () => {
    const share = await loaded();
    const before = share.preview.value;
    await new Promise((resolve) => setTimeout(resolve, 5));
    await nextTick();
    expect(share.preview.value).toBe(before);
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
    share.options.includeIdentifiers = true;
    await nextTick();
    expect(share.link.value).toBeNull();
    expect(share.preview.value).toContain(BOARD_SERIAL);
  });

  it('desligar os identificadores durante a geração descarta o link, sem copiar', async () => {
    const share = await loaded();
    share.options.includeIdentifiers = true;
    await nextTick();
    expect(share.preview.value).toContain(BOARD_SERIAL);

    const pending = share.generate();
    share.options.includeIdentifiers = false;
    await nextTick();

    expect(await pending).toBeNull();
    expect(share.link.value).toBeNull();
    expect(await share.copy()).toBe(false);
    expect(writeText).not.toHaveBeenCalled();
  });

  it('marca a geração em andamento, para o painel travar as opções', async () => {
    const share = await loaded();
    const pending = share.generate();
    expect(share.generating.value).toBe(true);
    await pending;
    expect(share.generating.value).toBe(false);
  });

  it('um probe que falha deixa a seção vazia e registrada em errors', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'memory_info') throw { code: 'wmi' };
      return byCommand[command];
    });
    const share = await loaded();
    expect(share.report.value?.memory).toBeNull();
    expect(share.report.value?.errors).toEqual([{ section: 'memory', code: 'wmi' }]);
  });
});
