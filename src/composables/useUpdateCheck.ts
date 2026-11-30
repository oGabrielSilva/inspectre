import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { computed, ref } from 'vue';

import { readUpdatePrefs, writeUpdatePrefs, type UpdatePrefs } from '@/shared/update/prefs';
import {
  checkLatestRelease,
  compareVersions,
  shouldCheckNow,
  type UpdateCheckResult,
} from '@/shared/update/version';
import { logger } from '@/utils/logger';

/**
 * Versão do app e aviso de versão nova. Só avisa: abrir a página da release
 * fica com o usuário, nada é baixado ou instalado. A checagem automática roda
 * ao abrir, no máximo uma vez por dia, e pode ser desligada.
 */
export function useUpdateCheck(options: { now?: () => number } = {}) {
  const now = options.now ?? Date.now;

  const version = ref<string | null>(null);
  const prefs = ref<UpdatePrefs>(readUpdatePrefs());
  /** Resultado da última checagem desta sessão (a manual mostra erros). */
  const result = ref<UpdateCheckResult | null>(null);
  const checking = ref(false);

  const available = computed(() => {
    const latest = prefs.value.latest;
    if (!latest || !version.value) return null;
    return compareVersions(latest.version, version.value) === 1 ? latest : null;
  });

  function save(next: Partial<UpdatePrefs>) {
    prefs.value = { ...prefs.value, ...next };
    writeUpdatePrefs(prefs.value);
  }

  async function run(): Promise<UpdateCheckResult | null> {
    if (!version.value || checking.value) return null;
    checking.value = true;
    try {
      const outcome = await checkLatestRelease(version.value);
      if (outcome.kind === 'available') {
        save({ lastCheckedAt: now(), latest: { version: outcome.version, tag: outcome.tag } });
      } else if (outcome.kind === 'upToDate') {
        save({ lastCheckedAt: now(), latest: null });
      } else {
        logger.warn('checagem de atualização falhou', outcome.reason);
      }
      return outcome;
    } finally {
      checking.value = false;
    }
  }

  async function init() {
    try {
      version.value = await getVersion();
    } catch (error: unknown) {
      logger.error('falha ao ler a versão do app', error);
      return;
    }
    if (
      shouldCheckNow({
        enabled: prefs.value.auto,
        lastCheckedAt: prefs.value.lastCheckedAt,
        now: now(),
      })
    ) {
      const outcome = await run();
      // Em silêncio: só a versão nova aparece, no menu lateral.
      if (outcome?.kind === 'available') result.value = outcome;
    }
  }

  async function checkNow() {
    const outcome = await run();
    if (outcome) result.value = outcome;
  }

  function setAuto(enabled: boolean) {
    save({ auto: enabled });
  }

  /** Abre a página da release no navegador. Devolve false se não abriu. */
  async function openRelease(): Promise<boolean> {
    const tag = available.value?.tag;
    if (!tag) return false;
    try {
      await invoke('open_release_page', { tag });
      return true;
    } catch (error: unknown) {
      logger.error('falha ao abrir a página da release', error);
      return false;
    }
  }

  return {
    version,
    auto: computed(() => prefs.value.auto),
    available,
    result,
    checking,
    init,
    checkNow,
    setAuto,
    openRelease,
  };
}
