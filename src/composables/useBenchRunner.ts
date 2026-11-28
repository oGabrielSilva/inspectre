import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { ref } from 'vue';

import { normalizeError, type InspectreErrorPayload } from '@/shared/errors';
import type { BenchProgress } from '@/shared/generated/BenchProgress';
import type { BenchReport } from '@/shared/generated/BenchReport';
import { logger } from '@/utils/logger';

// Estado no escopo do módulo: sair e voltar para a aba Bench enquanto ele
// roda mostra o progresso atual em vez de permitir um segundo bench em
// paralelo, que dividiria a CPU e distorceria os dois resultados.
const running = ref(false);
const report = ref<BenchReport | null>(null);
const progress = ref<BenchProgress | null>(null);
const error = ref<InspectreErrorPayload | null>(null);

async function start(durationSecs = 3) {
  if (running.value) return;
  running.value = true;
  progress.value = null;
  report.value = null;
  error.value = null;

  let unlisten: UnlistenFn | undefined;
  try {
    unlisten = await listen<BenchProgress>('bench:progress', (event) => {
      progress.value = event.payload;
    });
    report.value = await invoke<BenchReport>('run_bench', { durationSecs });
  } catch (err) {
    error.value = normalizeError(err);
    logger.warn('bench falhou', err);
  } finally {
    unlisten?.();
    running.value = false;
    progress.value = null;
  }
}

export function useBenchRunner() {
  return { running, report, progress, error, start };
}
