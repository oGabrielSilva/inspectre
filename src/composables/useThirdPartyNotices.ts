import { invoke } from '@tauri-apps/api/core';
import { ref } from 'vue';

import { logger } from '@/utils/logger';

/** Avisos de licença de terceiros, embutidos no binário pelo backend. */
export function useThirdPartyNotices() {
  const text = ref<string | null>(null);
  const failed = ref(false);

  async function load() {
    if (text.value !== null) return;
    try {
      text.value = await invoke<string>('third_party_notices');
      failed.value = false;
    } catch (error: unknown) {
      failed.value = true;
      logger.error('falha ao ler os avisos de terceiros', error);
    }
  }

  return { text, failed, load };
}
