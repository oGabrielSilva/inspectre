import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.fn();
const unlisten = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => unlisten) }));

describe('useBenchRunner', () => {
  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
    unlisten.mockReset();
  });

  it('expõe o erro do backend e libera o estado de execução', async () => {
    invoke.mockRejectedValue({ code: 'probe', details: { domain: 'bench' } });
    const { useBenchRunner } = await import('@/composables/useBenchRunner');
    const runner = useBenchRunner();

    await runner.start(3);

    expect(runner.error.value?.code).toBe('probe');
    expect(runner.running.value).toBe(false);
    expect(unlisten).toHaveBeenCalledOnce();
  });

  it('compartilha o estado entre instâncias para não rodar dois benches', async () => {
    let finish!: (value: unknown) => void;
    invoke.mockReturnValue(new Promise((resolve) => (finish = resolve)));
    const { useBenchRunner } = await import('@/composables/useBenchRunner');

    const first = useBenchRunner();
    const running = first.start(3);
    await vi.waitFor(() => expect(invoke).toHaveBeenCalledOnce());

    const second = useBenchRunner();
    expect(second.running.value).toBe(true);
    await second.start(3);
    expect(invoke).toHaveBeenCalledOnce();

    finish({ sha256: null, aes256: null, prime: null, totalDurationMs: 1 });
    await running;
    expect(second.report.value?.totalDurationMs).toBe(1);
  });
});
