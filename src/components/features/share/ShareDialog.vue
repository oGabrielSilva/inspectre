<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';

import ReportView from '@/components/features/share/ReportView.vue';
import { useShareReport } from '@/composables/useShareReport';
import { ShareLinkError } from '@/shared/share/codec';
import { REPORT_SECTIONS } from '@/shared/share/report';
import { logger } from '@/utils/logger';

const open = defineModel<boolean>('open', { default: false });

const { t } = useI18n();
const share = useShareReport();
const generating = ref(false);
const status = ref<'copied' | 'copyFailed' | 'tooLarge' | null>(null);

watch(
  open,
  (value) => {
    if (value) {
      status.value = null;
      share.load();
    }
  },
  { immediate: true },
);

watch(share.link, (value) => {
  if (!value) status.value = null;
});

const tabs = computed(() => [
  { label: t('share.preview.readable'), slot: 'readable' as const, icon: 'i-lucide-eye' },
  { label: t('share.preview.json'), slot: 'json' as const, icon: 'i-lucide-braces' },
]);

const hasAnySection = computed(() => REPORT_SECTIONS.some((s) => share.report.value[s] !== null));

const failedLabel = computed(() =>
  share.failed.value.map((s) => t(`share.sections.${s}`)).join(', '),
);

async function onGenerate() {
  if (generating.value) return;
  generating.value = true;
  status.value = null;
  try {
    await share.generate();
    status.value = (await share.copy()) ? 'copied' : 'copyFailed';
  } catch (error) {
    if (error instanceof ShareLinkError && error.code === 'too-large') {
      status.value = 'tooLarge';
    } else {
      logger.error('falha ao gerar link', error);
      status.value = 'copyFailed';
    }
  } finally {
    generating.value = false;
  }
}

async function onCopyAgain() {
  status.value = (await share.copy()) ? 'copied' : 'copyFailed';
}
</script>

<template>
  <UModal
    v-model:open="open"
    :title="t('share.dialog.title')"
    :description="t('share.dialog.description')"
    :ui="{ content: 'sm:max-w-3xl' }"
  >
    <template #body>
      <div class="space-y-4">
        <UAlert
          color="warning"
          variant="subtle"
          icon="i-lucide-triangle-alert"
          :title="t('share.notice.title')"
          :description="t('share.notice.description')"
        />

        <div class="flex items-start gap-2">
          <UBadge color="neutral" variant="outline" icon="i-lucide-badge-info">
            {{ t('share.selfReported') }}
          </UBadge>
          <span class="text-dimmed text-xs">{{ t('share.selfReportedHint') }}</span>
        </div>

        <div class="space-y-2">
          <div class="text-xs font-medium">{{ t('share.options.sections') }}</div>
          <div class="flex flex-wrap gap-x-4 gap-y-2">
            <UCheckbox
              v-for="section in REPORT_SECTIONS"
              :key="section"
              v-model="share.options.sections[section]"
              :label="t(`share.sections.${section}`)"
            />
          </div>
          <USwitch
            v-model="share.options.includeSerials"
            :label="t('share.options.serials')"
            :description="t('share.options.serialsHint')"
          />
        </div>

        <p v-if="share.failed.value.length" class="text-error text-xs">
          {{ t('share.failed', { sections: failedLabel }) }}
        </p>
        <p
          v-if="share.options.sections.bench && !share.report.value.bench"
          class="text-dimmed text-xs"
        >
          {{ t('share.preview.noBench') }}
        </p>

        <UTabs :items="tabs" size="sm" variant="link">
          <template #readable>
            <div class="max-h-72 overflow-auto pt-2">
              <ReportView v-if="hasAnySection" :report="share.report.value" />
              <p v-else class="text-dimmed text-sm">{{ t('share.preview.empty') }}</p>
            </div>
          </template>
          <template #json>
            <p class="text-dimmed pt-2 text-xs">{{ t('share.preview.jsonHint') }}</p>
            <pre
              class="bg-elevated mt-2 max-h-72 overflow-auto rounded p-2 font-mono text-[11px] leading-tight"
              >{{ share.preview.value }}</pre>
          </template>
        </UTabs>

        <div v-if="share.link.value" class="space-y-1">
          <div class="flex items-baseline justify-between text-xs">
            <span class="font-medium">{{ t('share.result.label') }}</span>
            <span class="text-dimmed font-mono">
              {{ t('share.result.size', { chars: share.link.value.length }) }}
            </span>
          </div>
          <UTextarea
            :model-value="share.link.value"
            readonly
            :rows="3"
            class="w-full font-mono text-[11px]"
            @focus="($event.target as HTMLTextAreaElement).select()"
          />
          <p class="text-dimmed text-xs">{{ t('share.result.viewerPending') }}</p>
        </div>

        <p
          v-if="status"
          :class="status === 'copied' ? 'text-success' : 'text-error'"
          class="text-xs"
        >
          {{ t(`share.result.${status}`) }}
        </p>
      </div>
    </template>

    <template #footer>
      <div class="flex w-full justify-end gap-2">
        <UButton
          color="neutral"
          variant="ghost"
          :label="t('share.actions.close')"
          @click="open = false"
        />
        <UButton
          v-if="share.link.value"
          color="neutral"
          variant="outline"
          icon="i-lucide-copy"
          :label="t('share.actions.copy')"
          @click="onCopyAgain"
        />
        <UButton
          color="primary"
          icon="i-lucide-link"
          :label="t('share.actions.generate')"
          :loading="generating || share.loading.value"
          :disabled="!hasAnySection || share.loading.value"
          @click="onGenerate"
        />
      </div>
    </template>
  </UModal>
</template>
