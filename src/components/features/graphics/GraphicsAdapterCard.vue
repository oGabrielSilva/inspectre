<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import AppCard from '@/components/ui/AppCard.vue';
import AppValue from '@/components/ui/AppValue.vue';
import {
  formatBytes,
  formatHex,
  formatMhz,
  formatPcieLink,
  formatTemperature,
} from '@/shared/format';
import type { GraphicsAdapter } from '@/shared/generated/GraphicsAdapter';

const props = defineProps<{
  adapter: GraphicsAdapter;
}>();

const { t } = useI18n();

const vendorLabel = computed(() => t(`graphics.vendors.${props.adapter.vendor}`));
const kindLabel = computed(() => t(`graphics.kinds.${props.adapter.kind}`));

const kindColor = computed(() => {
  switch (props.adapter.kind) {
    case 'dedicated':
      return 'primary';
    case 'integrated':
      return 'info';
    case 'software':
      return 'warning';
    default:
      return 'neutral';
  }
});

function formatMemory(bytes: NonNullable<unknown>): string {
  return formatBytes(bytes as number);
}

const resolutionLabel = computed(() => {
  const r = props.adapter.currentResolution;
  return r ? `${r.width} × ${r.height}` : null;
});

const currentLinkLabel = computed(() => {
  const link = props.adapter.pcieLink;
  return link
    ? formatPcieLink(link.currentGeneration, link.currentWidth, link.currentSpeedGts)
    : null;
});

const maxLinkLabel = computed(() => {
  const link = props.adapter.pcieLink;
  return link ? formatPcieLink(link.maxGeneration, link.maxWidth, link.maxSpeedGts) : null;
});

// A temperatura da NVIDIA aparece na linha geral de temperatura do adapter.
const nvidiaRows = computed(() => {
  const n = props.adapter.nvidia;
  if (!n) return [];
  const mhz = (v: number | null) => (v === null ? null : formatMhz(v));
  const pct = (v: number | null) => (v === null ? null : `${v}%`);
  const vram =
    n.memoryUsedBytes !== null && n.memoryTotalBytes !== null
      ? `${formatBytes(n.memoryUsedBytes)} / ${formatBytes(n.memoryTotalBytes)}`
      : null;
  return [
    { key: 'gpuClock', value: mhz(n.gpuClockMhz) },
    { key: 'maxGpuClock', value: mhz(n.maxGpuClockMhz) },
    { key: 'memoryClock', value: mhz(n.memoryClockMhz) },
    { key: 'maxMemoryClock', value: mhz(n.maxMemoryClockMhz) },
    { key: 'gpuUtilization', value: pct(n.gpuUtilizationPct) },
    { key: 'memoryUtilization', value: pct(n.memoryUtilizationPct) },
    { key: 'power', value: n.powerW === null ? null : `${n.powerW.toFixed(1)} W` },
    { key: 'memoryUsed', value: vram },
    { key: 'cudaCores', value: n.cudaCores },
    { key: 'vbios', value: n.vbiosVersion },
  ];
});

const refreshLabel = computed(() =>
  props.adapter.refreshRateHz ? `${props.adapter.refreshRateHz} Hz` : null,
);
</script>

<template>
  <AppCard>
    <template #header>
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="min-w-0 flex-1">
          <h2 class="truncate text-sm font-semibold">{{ adapter.name }}</h2>
          <div class="text-dimmed text-xs">{{ vendorLabel }}</div>
        </div>
        <UBadge :color="kindColor" variant="subtle" size="xs">{{ kindLabel }}</UBadge>
      </div>
    </template>

    <dl class="grid grid-cols-2 gap-x-6 gap-y-2 text-xs sm:grid-cols-3">
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.dedicatedMemory') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="adapter.dedicatedMemoryBytes" :format="formatMemory" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.sharedMemory') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="adapter.sharedMemoryBytes" :format="formatMemory" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.resolution') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="resolutionLabel" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.refreshRate') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="refreshLabel" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.driverVersion') }}</dt>
        <dd class="text-default font-mono">
          <AppValue :value="adapter.driverVersion" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.driverDate') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="adapter.driverDate" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.videoProcessor') }}</dt>
        <dd class="text-default">
          <AppValue :value="adapter.videoProcessor" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.pcieCurrent') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="currentLinkLabel" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.pcieMax') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="maxLinkLabel" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.temperature') }}</dt>
        <dd class="text-default font-mono tabular-nums">
          <AppValue :value="adapter.temperatureC" :format="formatTemperature" />
        </dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.vendorId') }}</dt>
        <dd class="text-default font-mono tabular-nums">{{ formatHex(adapter.vendorId) }}</dd>
      </div>
      <div>
        <dt class="text-dimmed">{{ t('graphics.fields.deviceId') }}</dt>
        <dd class="text-default font-mono tabular-nums">{{ formatHex(adapter.deviceId) }}</dd>
      </div>
    </dl>

    <div v-if="adapter.nvidia" class="border-default mt-3 border-t pt-3">
      <h3 class="text-dimmed mb-2 text-xs font-medium">{{ t('graphics.sections.nvidia') }}</h3>
      <dl class="grid grid-cols-2 gap-x-6 gap-y-2 text-xs sm:grid-cols-3">
        <div v-for="row in nvidiaRows" :key="row.key">
          <dt class="text-dimmed">{{ t(`graphics.fields.nvidia.${row.key}`) }}</dt>
          <dd class="text-default font-mono tabular-nums">
            <AppValue :value="row.value" />
          </dd>
        </div>
      </dl>
    </div>
  </AppCard>
</template>
