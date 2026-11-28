import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { onMounted, onUnmounted, ref } from 'vue';

import { createLiveStream } from '@/composables/liveStream';
import type { MemoryLiveTick } from '@/shared/generated/MemoryLiveTick';
import { logger } from '@/utils/logger';

export function useMemoryLiveStream(intervalMs = 1000) {
  const live = ref<MemoryLiveTick | null>(null);
  const stream = createLiveStream<MemoryLiveTick>({
    listen: (handler) => listen<MemoryLiveTick>('memory:live', (event) => handler(event.payload)),
    start: () => invoke<number>('start_memory_live_stream', { intervalMs }),
    stop: (streamId) => invoke('stop_memory_live_stream', { streamId }),
    onTick: (tick) => {
      live.value = tick;
    },
    onError: (stage, err) => logger.warn(`falha no stream memory:live (${stage})`, err),
  });

  onMounted(() => stream.open());
  onUnmounted(() => stream.close());

  return { live };
}
