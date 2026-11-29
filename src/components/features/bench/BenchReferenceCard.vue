<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from 'vue-i18n';

import AppButton from '@/components/ui/AppButton.vue';
import AppCard from '@/components/ui/AppCard.vue';
import { REFERENCE_ENTRIES } from '@/shared/bench/referenceTable';
import { logger } from '@/utils/logger';

const { t, locale } = useI18n();

function contribute() {
  invoke('open_reference_contribution', { locale: locale.value }).catch((err) =>
    logger.error('falha ao abrir o formulário de contribuição', err),
  );
}
</script>

<template>
  <AppCard>
    <template #header>
      <div class="flex items-center justify-between gap-2">
        <div class="min-w-0">
          <h2 class="text-sm font-semibold">{{ t('bench.reference.title') }}</h2>
          <p class="text-dimmed text-xs">{{ t('bench.reference.description') }}</p>
        </div>
        <AppButton
          :label="t('bench.reference.contribute')"
          icon="i-lucide-github"
          color="neutral"
          variant="outline"
          size="xs"
          @click="contribute"
        />
      </div>
    </template>

    <p v-if="!REFERENCE_ENTRIES.length" class="text-dimmed text-sm">
      {{ t('bench.reference.empty') }}
    </p>

    <table v-else class="w-full text-xs">
      <thead>
        <tr class="text-dimmed border-default border-b text-left">
          <th class="py-2 pr-3 font-medium">{{ t('bench.history.cpu') }}</th>
          <th class="py-2 pr-3 font-medium">{{ t('cpu.fields.threads') }}</th>
          <th class="py-2 pr-3 font-medium">{{ t('bench.reference.source') }}</th>
          <th class="py-2 font-medium">{{ t('bench.reference.measuredAt') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="entry in REFERENCE_ENTRIES"
          :key="entry.id"
          class="border-default border-b last:border-0"
        >
          <td class="py-1.5 pr-3">
            <div>{{ entry.cpu }}</div>
            <div class="text-dimmed">{{ entry.os }}</div>
          </td>
          <td class="py-1.5 pr-3 font-mono tabular-nums">
            {{ entry.cores }}C / {{ entry.threads }}T
          </td>
          <td class="py-1.5 pr-3">
            {{ t(`bench.reference.kinds.${entry.source.kind}`) }}
            <span v-if="entry.source.contributor" class="text-dimmed">
              · {{ entry.source.contributor }}
            </span>
          </td>
          <td class="py-1.5 font-mono">{{ entry.source.measuredAt }}</td>
        </tr>
      </tbody>
    </table>
  </AppCard>
</template>
