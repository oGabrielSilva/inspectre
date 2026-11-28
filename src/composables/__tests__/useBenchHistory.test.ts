import { beforeEach, describe, expect, it, vi } from 'vitest';

import { benchEntry } from '@/shared/report/__tests__/fixtures';

const invoke = vi.fn();
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

describe('useBenchHistory', () => {
  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
  });

  it('carrega o histórico do backend', async () => {
    invoke.mockResolvedValue([benchEntry('b'), benchEntry('a')]);
    const { useBenchHistory } = await import('@/composables/useBenchHistory');
    const history = useBenchHistory();
    await history.load();
    expect(invoke).toHaveBeenCalledWith('bench_history');
    expect(history.entries.value.map((e) => e.id)).toEqual(['b', 'a']);
  });

  it('remove uma execução e recarrega', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'delete_bench_history_entry') return true;
      return [benchEntry('b')];
    });
    const { useBenchHistory } = await import('@/composables/useBenchHistory');
    const history = useBenchHistory();
    await history.remove('a');
    expect(invoke).toHaveBeenCalledWith('delete_bench_history_entry', { id: 'a' });
    expect(history.entries.value.map((e) => e.id)).toEqual(['b']);
  });

  it('limpa tudo', async () => {
    invoke.mockResolvedValueOnce(undefined);
    const { useBenchHistory } = await import('@/composables/useBenchHistory');
    const history = useBenchHistory();
    history.entries.value = [benchEntry('a')];
    await history.clear();
    expect(invoke).toHaveBeenCalledWith('clear_bench_history');
    expect(history.entries.value).toEqual([]);
  });

  it('guarda o erro sem lançar', async () => {
    invoke.mockRejectedValue({ code: 'internal', details: 'disco cheio' });
    const { useBenchHistory } = await import('@/composables/useBenchHistory');
    const history = useBenchHistory();
    await history.load();
    expect(history.error.value?.code).toBe('internal');
    expect(history.loading.value).toBe(false);
  });
});
