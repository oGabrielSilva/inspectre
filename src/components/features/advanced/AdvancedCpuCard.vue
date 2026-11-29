<script setup lang="ts">
import { useI18n } from 'vue-i18n';

import AdvancedIssue from '@/components/features/advanced/AdvancedIssue.vue';
import AppCard from '@/components/ui/AppCard.vue';
import AppDataRow from '@/components/ui/AppDataRow.vue';
import type { AdvancedCpu } from '@/shared/generated/AdvancedCpu';

defineProps<{
  cpu: AdvancedCpu;
}>();

const { t } = useI18n();

const fixed = (digits: number) => (v: NonNullable<unknown>) => (v as number).toFixed(digits);
</script>

<template>
  <AppCard :title="t('advanced.sections.cpu')">
    <div class="space-y-3">
      <AdvancedIssue v-if="cpu.issue" :issue="cpu.issue" />
      <div class="space-y-1">
        <AppDataRow
          :label="t('advanced.fields.packageTemperature')"
          :value="cpu.packageTemperatureC"
          :format="fixed(1)"
          unit="°C"
        />
        <AppDataRow
          :label="t('advanced.fields.tjMax')"
          :value="cpu.tjMaxC"
          :format="fixed(0)"
          unit="°C"
        />
        <AppDataRow
          :label="t('advanced.fields.coreVoltage')"
          :value="cpu.coreVoltageV"
          :format="fixed(3)"
          unit="V"
        />
        <AppDataRow
          :label="t('advanced.fields.bclk')"
          :value="cpu.bclkMhz"
          :format="fixed(2)"
          unit="MHz"
        />
        <AppDataRow
          :label="t('advanced.fields.baseMultiplier')"
          :value="cpu.baseMultiplier"
          :format="(v) => `x${(v as number).toFixed(2)}`"
        />
      </div>
    </div>
  </AppCard>
</template>
