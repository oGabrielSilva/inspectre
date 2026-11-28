import { describe, expect, it, vi } from 'vitest';

import { createLiveStream } from '@/composables/liveStream';

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => (resolve = r));
  return { promise, resolve };
}

describe('createLiveStream', () => {
  it('abre o listener, inicia o stream e para pelo id recebido', async () => {
    const unlisten = vi.fn();
    const stop = vi.fn().mockResolvedValue(undefined);
    let emit: (n: number) => void = () => {};
    const onTick = vi.fn();
    const stream = createLiveStream<number>({
      listen: async (handler) => {
        emit = handler;
        return unlisten;
      },
      start: vi.fn().mockResolvedValue(7),
      stop,
      onTick,
    });

    await stream.open();
    emit(42);
    expect(onTick).toHaveBeenCalledWith(42);

    await stream.close();
    expect(unlisten).toHaveBeenCalledOnce();
    expect(stop).toHaveBeenCalledWith(7);
  });

  it('fecha antes do start resolver: para o stream assim que o id chega', async () => {
    const started = deferred<number>();
    const unlisten = vi.fn();
    const stop = vi.fn().mockResolvedValue(undefined);
    const start = vi.fn(() => started.promise);
    const stream = createLiveStream<number>({
      listen: async () => unlisten,
      start,
      stop,
      onTick: vi.fn(),
    });

    const opening = stream.open();
    await vi.waitFor(() => expect(start).toHaveBeenCalled());
    const closing = stream.close();
    started.resolve(3);
    await Promise.all([opening, closing]);

    expect(stop).toHaveBeenCalledWith(3);
    expect(unlisten).toHaveBeenCalledOnce();
  });

  it('fecha antes do listen resolver: remove o listener e não inicia', async () => {
    const listening = deferred<() => void>();
    const unlisten = vi.fn();
    const start = vi.fn().mockResolvedValue(1);
    const stop = vi.fn().mockResolvedValue(undefined);
    const stream = createLiveStream<number>({
      listen: () => listening.promise,
      start,
      stop,
      onTick: vi.fn(),
    });

    const opening = stream.open();
    await stream.close();
    listening.resolve(unlisten);
    await opening;

    expect(unlisten).toHaveBeenCalledOnce();
    expect(start).not.toHaveBeenCalled();
    expect(stop).not.toHaveBeenCalled();
  });

  it('ignora ticks depois de fechado', async () => {
    let emit: (n: number) => void = () => {};
    const onTick = vi.fn();
    const stream = createLiveStream<number>({
      listen: async (handler) => {
        emit = handler;
        return () => {};
      },
      start: vi.fn().mockResolvedValue(1),
      stop: vi.fn().mockResolvedValue(undefined),
      onTick,
    });

    await stream.open();
    await stream.close();
    emit(1);
    expect(onTick).not.toHaveBeenCalled();
  });
});
