<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core';
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';

import AppButton from '@/components/ui/AppButton.vue';
import { useFeedback } from '@/composables/useFeedback';
import { useReportExport } from '@/composables/useReportExport';
import { normalizeError } from '@/shared/errors';
import type { ReportFormat } from '@/shared/report/render';
import { logger } from '@/utils/logger';

const open = defineModel<boolean>('open', { default: false });

const { t, locale } = useI18n();
const feedback = useFeedback();
const { exporting, exportReport } = useReportExport();

const format = ref<ReportFormat>('html');
const includeIdentifiers = ref(false);

// O modal fica montado a vida toda do app. Incluir seriais é decisão de cada
// exportação: a chave volta a desligar sempre que o modal abre ou fecha, seja
// por salvar, cancelar, Esc, X ou clique fora.
watch(open, () => {
  includeIdentifiers.value = false;
});

const formats = computed(() =>
  (['html', 'txt', 'json'] as const).map((value) => ({
    value,
    label: t(`report.export.formats.${value}`),
    description: t(`report.export.formatHints.${value}`),
  })),
);

async function onSave() {
  try {
    const result = await exportReport({
      format: format.value,
      includeIdentifiers: includeIdentifiers.value,
      locale: locale.value,
      t,
    });
    if (!result.path) return;
    open.value = false;

    const action = {
      icon: 'i-lucide-file-text',
      label: t('report.export.open'),
      onClick: () => {
        invoke('open_last_report').catch((err) => logger.error('falha ao abrir relatório', err));
      },
    };
    if (result.errors.length) {
      const sections = result.errors.map((e) => t(`report.sectionNames.${e.section}`)).join(', ');
      feedback.warning({
        title: t('report.export.partial.title'),
        description: t('report.export.partial.description', { sections }),
        actions: [action],
      });
    } else {
      feedback.success({
        title: t('report.export.success.title'),
        description: t('report.export.success.description', { path: result.path }),
        actions: [action],
      });
    }
  } catch (err) {
    feedback.error({ code: normalizeError(err).code });
    logger.error('falha ao exportar relatório', err);
  }
}
</script>

<template>
  <UModal
    v-model:open="open"
    :title="t('report.export.title')"
    :description="t('report.export.description')"
  >
    <template #body>
      <div class="space-y-5">
        <URadioGroup
          v-model="format"
          :legend="t('report.export.format')"
          :items="formats"
          variant="table"
        />
        <USwitch
          v-model="includeIdentifiers"
          :label="t('report.export.includeIdentifiers')"
          :description="t('report.export.includeIdentifiersHelp')"
          color="warning"
        />
      </div>
    </template>

    <template #footer>
      <div class="flex w-full justify-end gap-2">
        <AppButton
          :label="t('common.actions.cancel')"
          color="neutral"
          variant="ghost"
          :disabled="exporting"
          @click="open = false"
        />
        <AppButton
          :label="exporting ? t('report.export.collecting') : t('report.export.save')"
          icon="i-lucide-file-down"
          color="primary"
          :loading="exporting"
          :disabled="exporting"
          @click="onSave"
        />
      </div>
    </template>
  </UModal>
</template>
