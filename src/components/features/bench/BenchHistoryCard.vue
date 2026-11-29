<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import AppButton from '@/components/ui/AppButton.vue';
import AppCard from '@/components/ui/AppCard.vue';
import { useBenchHistory } from '@/composables/useBenchHistory';
import { HISTORY_MAX_ENTRIES } from '@/shared/bench/reference';
import { formatThroughput } from '@/shared/format';
import type { BenchHistoryEntry } from '@/shared/generated/BenchHistoryEntry';

const { t, locale } = useI18n();
const { entries, loading, remove, clear } = useBenchHistory();

const confirmingClear = ref(false);
let confirmTimer: ReturnType<typeof setTimeout> | undefined;

function onClear() {
  if (!confirmingClear.value) {
    confirmingClear.value = true;
    confirmTimer = setTimeout(() => (confirmingClear.value = false), 4000);
    return;
  }
  clearTimeout(confirmTimer);
  confirmingClear.value = false;
  void clear();
}

onBeforeUnmount(() => clearTimeout(confirmTimer));

function dateLabel(entry: BenchHistoryEntry): string {
  return new Date(entry.recordedAt).toLocaleString(locale.value, {
    dateStyle: 'short',
    timeStyle: 'short',
  });
}
</script>

<template>
  <AppCard>
    <template #header>
      <div class="flex items-center justify-between gap-2">
        <div class="min-w-0">
          <h2 class="text-sm font-semibold">{{ t('bench.history.title') }}</h2>
          <p class="text-dimmed text-xs">
            {{ t('bench.history.description', { max: HISTORY_MAX_ENTRIES }) }}
          </p>
        </div>
        <AppButton
          v-if="entries.length"
          :label="confirmingClear ? t('bench.history.confirmClear') : t('bench.history.clear')"
          icon="i-lucide-trash-2"
          :color="confirmingClear ? 'error' : 'neutral'"
          variant="ghost"
          size="xs"
          :disabled="loading"
          @click="onClear"
        />
      </div>
    </template>

    <p v-if="!entries.length" class="text-dimmed text-sm">{{ t('bench.history.empty') }}</p>

    <div v-else class="max-h-72 overflow-auto">
      <table class="w-full text-xs">
        <thead class="bg-default sticky top-0">
          <tr class="text-dimmed border-default border-b text-left">
            <th class="py-2 pr-3 font-medium">{{ t('bench.history.date') }}</th>
            <th class="py-2 pr-3 font-medium">{{ t('bench.history.cpu') }}</th>
            <th class="py-2 pr-3 text-right font-medium">
              {{ t('bench.workloads.sha256') }}
            </th>
            <th class="py-2 pr-3 text-right font-medium">
              {{ t('bench.workloads.aes256') }}
            </th>
            <th class="py-2 pr-3 text-right font-medium">
              {{ t('bench.workloads.prime') }}
            </th>
            <th class="py-2 pr-3 font-medium">{{ t('bench.history.version') }}</th>
            <th class="py-2" />
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="entry in entries"
            :key="entry.id"
            class="border-default border-b last:border-0"
          >
            <td class="py-1.5 pr-3 whitespace-nowrap">{{ dateLabel(entry) }}</td>
            <td class="max-w-56 truncate py-1.5 pr-3" :title="entry.cpuName">
              {{ entry.cpuName }}
            </td>
            <td class="py-1.5 pr-3 text-right font-mono tabular-nums">
              {{
                formatThroughput(
                  entry.report.sha256.multiThread.throughput,
                  entry.report.sha256.unit,
                )
              }}
            </td>
            <td class="py-1.5 pr-3 text-right font-mono tabular-nums">
              {{
                formatThroughput(
                  entry.report.aes256.multiThread.throughput,
                  entry.report.aes256.unit,
                )
              }}
            </td>
            <td class="py-1.5 pr-3 text-right font-mono tabular-nums">
              {{
                formatThroughput(entry.report.prime.multiThread.throughput, entry.report.prime.unit)
              }}
            </td>
            <td class="text-dimmed py-1.5 pr-3 font-mono whitespace-nowrap">
              {{ entry.appVersion }} · b{{ entry.report.benchVersion }}
            </td>
            <td class="py-1.5 text-right">
              <UButton
                icon="i-lucide-x"
                color="neutral"
                variant="ghost"
                size="xs"
                :aria-label="t('bench.history.delete')"
                :disabled="loading"
                @click="remove(entry.id)"
              />
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </AppCard>
</template>
