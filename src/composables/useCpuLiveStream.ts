import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { onMounted, onUnmounted, ref } from 'vue';

import { createLiveStream } from '@/composables/liveStream';
import type { CpuLiveTick } from '@/shared/generated/CpuLiveTick';
import { logger } from '@/utils/logger';

export function useCpuLiveStream(intervalMs = 1000) {
  const live = ref<CpuLiveTick | null>(null);
  const stream = createLiveStream<CpuLiveTick>({
    listen: (handler) => listen<CpuLiveTick>('cpu:live', (event) => handler(event.payload)),
    start: () => invoke<number>('start_cpu_live_stream', { intervalMs }),
    stop: (streamId) => invoke('stop_cpu_live_stream', { streamId }),
    onTick: (tick) => {
      live.value = tick;
    },
    onError: (stage, err) => logger.warn(`falha no stream cpu:live (${stage})`, err),
  });

  onMounted(() => stream.open());
  onUnmounted(() => stream.close());

  return { live };
}
