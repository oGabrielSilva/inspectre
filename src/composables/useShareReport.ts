import { getVersion } from '@tauri-apps/api/app';
import { computed, reactive, ref, shallowRef, watch } from 'vue';

import { collectReportData } from '@/composables/useReportExport';
import type { ReportData, ReportError } from '@/shared/report/build';
import { buildShareUrl, encodeReportPayload } from '@/shared/share/codec';
import { buildShareReport, defaultShareOptions, serializeReport } from '@/shared/share/share';
import { logger } from '@/utils/logger';

type Loaded = { data: ReportData; errors: ReportError[]; appVersion: string; now: Date };

/**
 * Estado do painel "Compartilhar relatório".
 *
 * Nada aqui fala com a rede: os dados vêm dos probes locais e do histórico do
 * bench (a mesma coleta da exportação), o link é montado na memória e
 * "copiar" só escreve na área de transferência. O relatório só sai da
 * máquina quando o usuário cola o link em algum lugar.
 */
export function useShareReport(locale: () => string) {
  const loaded = shallowRef<Loaded | null>(null);
  const loading = ref(false);
  const options = reactive(defaultShareOptions());
  const link = ref<string | null>(null);
  const generating = ref(false);

  const report = computed(() =>
    loaded.value ? buildShareReport({ ...loaded.value, locale: locale() }, options) : null,
  );

  /** O texto exato que vai no link. */
  const preview = computed(() => (report.value ? serializeReport(report.value) : ''));

  // Um link gerado antes de mudar as opções não bate mais com a prévia.
  watch(preview, () => {
    link.value = null;
  });

  async function load() {
    loading.value = true;
    try {
      const [{ data, errors }, appVersion] = await Promise.all([
        collectReportData(),
        getVersion().catch(() => ''),
      ]);
      // A hora fica fixa desde a leitura, para a prévia não mudar sozinha.
      loaded.value = { data, errors, appVersion, now: new Date() };
    } finally {
      loading.value = false;
    }
  }

  /**
   * Monta o link com o texto da prévia. Se a prévia mudar enquanto comprime
   * (o usuário desligou os seriais, por exemplo), o resultado é descartado e
   * devolve `null`: o link nunca leva algo diferente do que está na tela.
   */
  async function generate(): Promise<string | null> {
    const text = preview.value;
    if (!text) throw new Error('relatório ainda não carregado');
    generating.value = true;
    try {
      const url = buildShareUrl(await encodeReportPayload(text));
      if (preview.value !== text) return null;
      link.value = url;
      return url;
    } finally {
      generating.value = false;
    }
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

  return { options, report, preview, link, loading, generating, load, generate, copy };
}
