import { invoke } from '@tauri-apps/api/core';
import { ref } from 'vue';

import { normalizeError, type InspectreErrorPayload } from '@/shared/errors';
import type { AdvancedSnapshot } from '@/shared/generated/AdvancedSnapshot';
import type { AdvancedStatus } from '@/shared/generated/AdvancedStatus';
import { logger } from '@/utils/logger';

/**
 * Modo avançado (PawnIO). O status só consulta o registro; o hardware só é
 * lido com o modo ligado pelo usuário e o PawnIO instalado.
 */
export function useAdvancedMode() {
  const status = ref<AdvancedStatus | null>(null);
  const snapshot = ref<AdvancedSnapshot | null>(null);
  const loading = ref(false);
  const error = ref<InspectreErrorPayload | null>(null);

  async function call<T>(command: string, args?: Record<string, unknown>): Promise<T | null> {
    try {
      return await invoke<T>(command, args);
    } catch (e) {
      const normalized = normalizeError(e);
      error.value = normalized;
      logger.warn('modo avançado falhou', command, normalized);
      return null;
    }
  }

  async function readIfReady() {
    if (!status.value?.enabled || status.value.availability !== 'installed') {
      snapshot.value = null;
      return;
    }
    snapshot.value = await call<AdvancedSnapshot>('advanced_snapshot');
  }

  async function refresh() {
    loading.value = true;
    error.value = null;
    try {
      status.value = await call<AdvancedStatus>('advanced_status');
      await readIfReady();
    } finally {
      loading.value = false;
    }
  }

  async function setEnabled(enabled: boolean) {
    loading.value = true;
    error.value = null;
    try {
      const next = await call<AdvancedStatus>('set_advanced_mode', { enabled });
      if (next) status.value = next;
      await readIfReady();
    } finally {
      loading.value = false;
    }
  }

  function openOfficialSite() {
    invoke('open_pawnio_site').catch((err) => logger.error('falha ao abrir o site do PawnIO', err));
  }

  return { status, snapshot, loading, error, refresh, setEnabled, openOfficialSite };
}
