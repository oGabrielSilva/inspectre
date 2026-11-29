<script setup lang="ts">
import { useI18n } from 'vue-i18n';

import AdvancedIssue from '@/components/features/advanced/AdvancedIssue.vue';
import AppCard from '@/components/ui/AppCard.vue';
import AppDataRow from '@/components/ui/AppDataRow.vue';
import type { AdvancedMemory } from '@/shared/generated/AdvancedMemory';

defineProps<{
  memory: AdvancedMemory;
}>();

const { t } = useI18n();
</script>

<template>
  <AppCard :title="t('advanced.sections.memory')">
    <div class="space-y-3">
      <AdvancedIssue v-if="memory.issue" :issue="memory.issue" />
      <div v-if="memory.timings" class="space-y-1">
        <AppDataRow
          :label="t('advanced.fields.dramClock')"
          :value="memory.timings.dramClockMhz"
          :format="(v) => (v as number).toFixed(0)"
          unit="MHz"
        />
        <AppDataRow :label="t('advanced.fields.cl')" :value="memory.timings.cl" />
        <AppDataRow :label="t('advanced.fields.trcdRd')" :value="memory.timings.trcdRd" />
        <AppDataRow :label="t('advanced.fields.trcdWr')" :value="memory.timings.trcdWr" />
        <AppDataRow :label="t('advanced.fields.trp')" :value="memory.timings.trp" />
        <AppDataRow :label="t('advanced.fields.tras')" :value="memory.timings.tras" />
        <AppDataRow :label="t('advanced.fields.trc')" :value="memory.timings.trc" />
        <AppDataRow
          :label="t('advanced.fields.commandRate')"
          :value="memory.timings.commandRate"
          :format="(v) => `${v}T`"
        />
      </div>
    </div>
  </AppCard>
</template>
