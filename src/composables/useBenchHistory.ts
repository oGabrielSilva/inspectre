import { invoke } from '@tauri-apps/api/core';
import { ref } from 'vue';

import { normalizeError, type InspectreErrorPayload } from '@/shared/errors';
import type { BenchHistoryEntry } from '@/shared/generated/BenchHistoryEntry';
import { logger } from '@/utils/logger';

// Escopo do módulo: a aba Bench e o runner veem a mesma lista.
const entries = ref<BenchHistoryEntry[]>([]);
const loading = ref(false);
const error = ref<InspectreErrorPayload | null>(null);

async function run(action: () => Promise<void>) {
  loading.value = true;
  error.value = null;
  try {
    await action();
  } catch (err) {
    error.value = normalizeError(err);
    logger.warn('histórico do bench falhou', err);
  } finally {
    loading.value = false;
  }
}

function load() {
  return run(async () => {
    entries.value = await invoke<BenchHistoryEntry[]>('bench_history');
  });
}

function remove(id: string) {
  return run(async () => {
    await invoke<boolean>('delete_bench_history_entry', { id });
    entries.value = await invoke<BenchHistoryEntry[]>('bench_history');
  });
}

function clear() {
  return run(async () => {
    await invoke('clear_bench_history');
    entries.value = [];
  });
}

export function useBenchHistory() {
  return { entries, loading, error, load, remove, clear };
}
