import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { computed, reactive, ref, watch } from 'vue';

import { useBenchRunner } from '@/composables/useBenchRunner';
import { buildShareUrl, encodeReportPayload } from '@/shared/share/codec';
import {
  buildReport,
  defaultShareOptions,
  localDate,
  serializeReport,
  type ReportSection,
  type ReportSources,
} from '@/shared/share/report';
import { logger } from '@/utils/logger';

type ProbeSection = Exclude<ReportSection, 'bench'>;

const PROBES: Record<ProbeSection, string> = {
  cpu: 'cpu_info',
  mainboard: 'mainboard_info',
  memory: 'memory_info',
  graphics: 'graphics_info',
};

/**
 * Estado do painel "Compartilhar relatório".
 *
 * Nada aqui fala com a rede: os dados vêm dos probes locais, o link é montado
 * na memória e "copiar" só escreve na área de transferência. O relatório só
 * sai da máquina quando o usuário cola o link em algum lugar.
 */
export function useShareReport() {
  const bench = useBenchRunner();
  const probed = ref<Omit<ReportSources, 'bench'>>({
    cpu: null,
    mainboard: null,
    memory: null,
    graphics: null,
  });
  const failed = ref<ProbeSection[]>([]);
  const loading = ref(false);
  const appVersion = ref('');
  const options = reactive(defaultShareOptions());
  const link = ref<string | null>(null);

  const report = computed(() =>
    buildReport({ ...probed.value, bench: bench.report.value }, options, {
      appVersion: appVersion.value,
      createdOn: localDate(),
    }),
  );

  /** O texto exato que vai no link. */
  const preview = computed(() => serializeReport(report.value));

  // Um link gerado antes de mudar as opções não bate mais com a prévia.
  watch(preview, () => {
    link.value = null;
  });

  async function load() {
    loading.value = true;
    try {
      const sections = Object.keys(PROBES) as ProbeSection[];
      const [version, ...results] = await Promise.allSettled([
        getVersion(),
        ...sections.map((section) => invoke(PROBES[section])),
      ]);
      appVersion.value = version.status === 'fulfilled' ? version.value : '';

      const next = { ...probed.value };
      const errors: ProbeSection[] = [];
      sections.forEach((section, i) => {
        const result = results[i]!;
        if (result.status === 'fulfilled') {
          (next as Record<ProbeSection, unknown>)[section] = result.value;
        } else {
          errors.push(section);
          logger.warn('probe falhou no relatório', section, result.reason);
        }
      });
      probed.value = next;
      failed.value = errors;
    } finally {
      loading.value = false;
    }
  }

  async function generate(): Promise<string> {
    const url = buildShareUrl(await encodeReportPayload(preview.value));
    link.value = url;
    return url;
  }

  async function copy(): Promise<boolean> {
    if (!link.value) return false;
    try {
      await navigator.clipboard.writeText(link.value);
      return true;
    } catch (error) {
      logger.warn('falha ao copiar o link', error);
      return false;
    }
  }

  return { options, report, preview, link, loading, failed, load, generate, copy };
}
