<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';

import AppCard from '@/components/ui/AppCard.vue';
import { useBenchHistory } from '@/composables/useBenchHistory';
import {
  compareBench,
  summarizeReport,
  WORKLOADS,
  type BenchSummary,
  type Delta,
} from '@/shared/bench/compare';
import { referenceSummary } from '@/shared/bench/reference';
import { REFERENCE_ENTRIES } from '@/shared/bench/referenceTable';
import { formatPercent, formatThroughput } from '@/shared/format';
import type { SharedView } from '@/shared/share/share';
import { openReportLink, type OpenResult } from '@/shared/share/view';

const { t, locale } = useI18n();
const { entries } = useBenchHistory();

type Option = {
  label: string;
  value: string;
  summary: BenchSummary;
  unit: (key: string) => string;
};

const UNITS: Record<string, string> = { sha256: 'B/s', aes256: 'B/s', prime: 'numbers/s' };

const historyOptions = computed<Option[]>(() =>
  entries.value.map((entry) => ({
    value: `h:${entry.id}`,
    label: `${new Date(entry.recordedAt).toLocaleString(locale.value, {
      dateStyle: 'short',
      timeStyle: 'short',
    })} · ${entry.cpuName}`,
    summary: summarizeReport(entry.report),
    unit: (key) => UNITS[key],
  })),
);

const referenceOptions = computed<Option[]>(() =>
  REFERENCE_ENTRIES.map((entry) => ({
    value: `r:${entry.id}`,
    label: `${entry.cpu} · ${entry.os}`,
    summary: referenceSummary(entry),
    unit: (key) => UNITS[key],
  })),
);

// Link de relatório colado pelo usuário: decodificado aqui mesmo, sem rede.
const linkInput = ref('');
const linkOpening = ref(false);
const linkResult = ref<OpenResult | null>(null);
const linkReport = computed<SharedView | null>(() =>
  linkResult.value?.ok ? linkResult.value.report : null,
);

const linkOptions = computed<Option[]>(() => {
  const bench = linkReport.value?.bench;
  if (!bench) return [];
  return [
    {
      value: 'l:link',
      label: `${bench.cpuName} · ${t('share.compare.group')}`,
      summary: bench.summary,
      unit: (key) => UNITS[key],
    },
  ];
});

async function onOpenLink() {
  if (!linkInput.value.trim() || linkOpening.value) return;
  linkOpening.value = true;
  try {
    linkResult.value = await openReportLink(linkInput.value);
    if (linkOptions.value.length) baselineId.value = 'l:link';
  } finally {
    linkOpening.value = false;
  }
}

const allOptions = computed(() => [
  ...historyOptions.value,
  ...referenceOptions.value,
  ...linkOptions.value,
]);

const runId = ref<string | undefined>();
const baselineId = ref<string | undefined>();

// Ao chegar uma execução nova, compara a mais recente com a anterior.
watch(
  () => entries.value[0]?.id,
  () => {
    runId.value = historyOptions.value[0]?.value;
    baselineId.value = historyOptions.value[1]?.value ?? referenceOptions.value[0]?.value;
  },
  { immediate: true },
);

const runItems = computed(() => historyOptions.value.map(({ label, value }) => ({ label, value })));

const baselineItems = computed(() => {
  const groups = [];
  if (historyOptions.value.length) {
    groups.push([
      { type: 'label' as const, label: t('bench.compare.groups.history') },
      ...historyOptions.value.map(({ label, value }) => ({ label, value })),
    ]);
  }
  if (referenceOptions.value.length) {
    groups.push([
      { type: 'label' as const, label: t('bench.compare.groups.reference') },
      ...referenceOptions.value.map(({ label, value }) => ({ label, value })),
    ]);
  }
  if (linkOptions.value.length) {
    groups.push([
      { type: 'label' as const, label: t('share.compare.group') },
      ...linkOptions.value.map(({ label, value }) => ({ label, value })),
    ]);
  }
  return groups;
});

const run = computed(() => allOptions.value.find((o) => o.value === runId.value));
const baseline = computed(() => allOptions.value.find((o) => o.value === baselineId.value));

const comparison = computed(() =>
  run.value && baseline.value ? compareBench(run.value.summary, baseline.value.summary) : null,
);

const unavailable = computed(() => t('common.states.unavailable'));

function deltaClass(delta: Delta | number | null): string {
  const value = typeof delta === 'number' || delta === null ? delta : delta.percent;
  if (value === null || Math.abs(value) < 0.05) return 'text-dimmed';
  return value > 0 ? 'text-success' : 'text-error';
}

function deltaLabel(delta: Delta): string {
  return formatPercent(delta.percent, unavailable.value);
}
</script>

<template>
  <AppCard :title="t('bench.compare.title')">
    <p v-if="!historyOptions.length" class="text-dimmed text-sm">
      {{ t('bench.compare.needRun') }}
    </p>

    <div v-else class="space-y-3">
      <div class="grid gap-3 sm:grid-cols-2">
        <UFormField :label="t('bench.compare.run')" size="sm">
          <USelect v-model="runId" :items="runItems" class="w-full" />
        </UFormField>
        <UFormField :label="t('bench.compare.baseline')" size="sm">
          <USelect
            v-model="baselineId"
            :items="baselineItems"
            :placeholder="t('bench.compare.baseline')"
            class="w-full"
          />
        </UFormField>
      </div>

      <div class="space-y-2">
        <div class="text-xs font-medium">{{ t('share.compare.title') }}</div>
        <p class="text-dimmed text-xs">{{ t('share.compare.description') }}</p>
        <div class="flex gap-2">
          <UInput
            v-model="linkInput"
            class="flex-1"
            size="sm"
            icon="i-lucide-link"
            :placeholder="t('share.compare.placeholder')"
            @keydown.enter="onOpenLink"
          />
          <UButton
            size="sm"
            color="neutral"
            variant="outline"
            :label="t('share.compare.action')"
            :loading="linkOpening"
            :disabled="!linkInput.trim()"
            @click="onOpenLink"
          />
        </div>
        <p v-if="linkResult && !linkResult.ok" class="text-error text-xs">
          {{ t(`share.errors.${linkResult.code}`) }}
        </p>
        <p v-else-if="linkReport && !linkReport.bench" class="text-dimmed text-xs">
          {{ t('share.compare.noBench') }}
        </p>
        <div
          v-if="baselineId === 'l:link' && linkReport?.bench"
          class="flex flex-wrap items-center gap-2"
        >
          <UBadge color="neutral" variant="outline" icon="i-lucide-badge-info">
            {{ t('share.selfReported') }}
          </UBadge>
          <span class="text-dimmed text-xs">
            {{
              t('share.compare.source', {
                cpu: linkReport.bench.cpuName,
                date: linkReport.generatedOn,
                version: linkReport.appVersion,
              })
            }}
          </span>
        </div>
      </div>

      <p v-if="!comparison" class="text-dimmed text-sm">{{ t('bench.compare.needBaseline') }}</p>

      <template v-else>
        <UAlert
          v-if="!comparison.comparable"
          color="warning"
          variant="subtle"
          icon="i-lucide-triangle-alert"
          :title="t('bench.compare.incompatible.title')"
          :description="
            t('bench.compare.incompatible.description', {
              a: run?.summary.benchVersion,
              b: baseline?.summary.benchVersion,
            })
          "
        />

        <div class="overflow-x-auto">
          <table class="w-full text-xs">
            <thead>
              <tr class="text-dimmed text-left">
                <th class="py-1 pr-3 font-medium" rowspan="2">{{ t('bench.compare.workload') }}</th>
                <th class="py-1 pr-3 text-center font-medium" colspan="3">
                  {{ t('bench.fields.singleThread') }}
                </th>
                <th class="py-1 text-center font-medium" colspan="3">
                  {{ t('bench.fields.multiThread') }}
                </th>
              </tr>
              <tr class="text-dimmed border-default border-b text-right">
                <th class="py-1 pr-3 font-normal">{{ t('bench.compare.current') }}</th>
                <th class="py-1 pr-3 font-normal">{{ t('bench.compare.base') }}</th>
                <th class="py-1 pr-3 font-normal">{{ t('bench.compare.delta') }}</th>
                <th class="py-1 pr-3 font-normal">{{ t('bench.compare.current') }}</th>
                <th class="py-1 pr-3 font-normal">{{ t('bench.compare.base') }}</th>
                <th class="py-1 font-normal">{{ t('bench.compare.delta') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="key in WORKLOADS" :key="key" class="border-default border-b">
                <td class="py-1.5 pr-3 font-medium">{{ t(`bench.workloads.${key}`) }}</td>
                <template v-for="mode in ['single', 'multi'] as const" :key="mode">
                  <td class="py-1.5 pr-3 text-right font-mono tabular-nums">
                    {{ formatThroughput(comparison.workloads[key][mode].current, UNITS[key]) }}
                  </td>
                  <td class="text-dimmed py-1.5 pr-3 text-right font-mono tabular-nums">
                    {{ formatThroughput(comparison.workloads[key][mode].baseline, UNITS[key]) }}
                  </td>
                  <td
                    class="py-1.5 pr-3 text-right font-mono tabular-nums"
                    :class="deltaClass(comparison.workloads[key][mode])"
                  >
                    {{ deltaLabel(comparison.workloads[key][mode]) }}
                  </td>
                </template>
              </tr>
              <tr>
                <td class="py-1.5 pr-3 font-medium" colspan="3">
                  {{ t('bench.compare.overall') }}
                </td>
                <td
                  class="py-1.5 pr-3 text-right font-mono font-semibold tabular-nums"
                  :class="deltaClass(comparison.overall.single)"
                >
                  {{ formatPercent(comparison.overall.single, unavailable) }}
                </td>
                <td colspan="2" />
                <td
                  class="py-1.5 text-right font-mono font-semibold tabular-nums"
                  :class="deltaClass(comparison.overall.multi)"
                >
                  {{ formatPercent(comparison.overall.multi, unavailable) }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </template>
    </div>
  </AppCard>
</template>
