import { invoke, type InvokeArgs } from '@tauri-apps/api/core';
import { ref } from 'vue';

import { useFeedback } from '@/composables/useFeedback';
import { normalizeError, type InspectreErrorPayload } from '@/shared/errors';
import { logger } from '@/utils/logger';

export type { InspectreErrorPayload };

export function useHardwareProbe<T>(command: string) {
  const data = ref<T | null>(null);
  const loading = ref(false);
  const error = ref<InspectreErrorPayload | null>(null);
  const feedback = useFeedback();

  async function load(args?: InvokeArgs) {
    loading.value = true;
    error.value = null;
    try {
      data.value = await invoke<T>(command, args);
    } catch (e) {
      const normalized = normalizeError(e);
      error.value = normalized;
      logger.warn('probe falhou', command, normalized);
      feedback.error({ code: normalized.code });
    } finally {
      loading.value = false;
    }
  }

  return {
    data,
    loading,
    error,
    load,
  };
}
