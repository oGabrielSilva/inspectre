<script setup lang="ts">
import { useI18n } from 'vue-i18n';

import AdvancedIssue from '@/components/features/advanced/AdvancedIssue.vue';
import AppCard from '@/components/ui/AppCard.vue';
import AppValue from '@/components/ui/AppValue.vue';
import type { AdvancedSpd } from '@/shared/generated/AdvancedSpd';
import type { SpdTimings } from '@/shared/generated/SpdTimings';

defineProps<{
  spd: AdvancedSpd;
}>();

const { t } = useI18n();

function describeJedec(timings: SpdTimings | null): string | null {
  if (!timings) return null;
  return `${timings.speedMts} MT/s ${timings.cl}-${timings.trcd}-${timings.trp}-${timings.tras}`;
}

function hex(address: number): string {
  return `0x${address.toString(16).toUpperCase()}`;
}
</script>

<template>
  <AppCard :title="t('advanced.sections.spd')">
    <div class="space-y-3">
      <AdvancedIssue v-if="spd.issue" :issue="spd.issue" />
      <p v-else-if="spd.slots.length === 0" class="text-muted text-sm">
        {{ t('advanced.spd.empty') }}
      </p>

      <div v-if="spd.slots.length" class="overflow-x-auto">
        <table class="w-full text-xs">
          <thead>
            <tr class="text-dimmed border-default border-b text-left">
              <th class="py-2 pr-3 font-medium">{{ t('advanced.fields.slot') }}</th>
              <th class="py-2 pr-3 font-medium">{{ t('advanced.fields.kind') }}</th>
              <th class="py-2 pr-3 font-medium">{{ t('advanced.fields.density') }}</th>
              <th class="py-2 pr-3 font-medium">{{ t('advanced.fields.jedec') }}</th>
              <th class="py-2 font-medium">{{ t('advanced.fields.dimmTemperature') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="slot in spd.slots"
              :key="slot.smbusAddress"
              class="border-default border-b last:border-0"
            >
              <td class="py-2 pr-3 font-mono">{{ hex(slot.smbusAddress) }}</td>
              <td class="py-2 pr-3 uppercase">{{ slot.kind }}</td>
              <td class="py-2 pr-3 font-mono tabular-nums">
                <AppValue :value="slot.dieDensityGbit" unit="Gbit" />
              </td>
              <td class="py-2 pr-3 font-mono tabular-nums">
                <AppValue :value="describeJedec(slot.timings)" />
                <span v-if="slot.limit" class="text-dimmed block">
                  {{ t(`advanced.spd.limit.${slot.limit}`) }}
                </span>
              </td>
              <td class="py-2 font-mono tabular-nums">
                <AppValue
                  :value="slot.temperatureC"
                  :format="(v) => (v as number).toFixed(2)"
                  unit="°C"
                />
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <p class="text-dimmed text-xs">{{ t('advanced.spd.xmpNote') }}</p>
    </div>
  </AppCard>
</template>
