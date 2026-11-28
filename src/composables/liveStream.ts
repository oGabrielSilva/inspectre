export type LiveStreamDeps<T> = {
  listen: (handler: (payload: T) => void) => Promise<() => void>;
  start: () => Promise<number>;
  stop: (streamId: number) => Promise<void>;
  onTick: (payload: T) => void;
  onError?: (stage: 'start' | 'stop', err: unknown) => void;
};

/**
 * Ciclo de vida de um stream ao vivo do backend, seguro contra desmontagem
 * no meio do caminho: se `close` chega antes de `listen` ou `start`
 * resolverem, o listener é removido e o stream é parado pelo id assim que
 * ele existir. Cada instância é de uso único (um mount).
 */
export function createLiveStream<T>(deps: LiveStreamDeps<T>) {
  let closed = false;
  let unlisten: (() => void) | undefined;
  let streamId: number | undefined;

  async function stopStream(id: number) {
    try {
      await deps.stop(id);
    } catch (err) {
      deps.onError?.('stop', err);
    }
  }

  return {
    async open(): Promise<void> {
      try {
        const off = await deps.listen((payload) => {
          if (!closed) deps.onTick(payload);
        });
        if (closed) {
          off();
          return;
        }
        unlisten = off;

        const id = await deps.start();
        if (closed) {
          await stopStream(id);
          return;
        }
        streamId = id;
      } catch (err) {
        deps.onError?.('start', err);
      }
    },

    async close(): Promise<void> {
      closed = true;
      unlisten?.();
      unlisten = undefined;
      if (streamId !== undefined) {
        const id = streamId;
        streamId = undefined;
        await stopStream(id);
      }
    },
  };
}
