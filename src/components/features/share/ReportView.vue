<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import type { SharedReport } from '@/shared/share/schema';
import { describeReport } from '@/shared/share/view';

const props = defineProps<{ report: SharedReport }>();

const { t } = useI18n();

// Só texto interpolado: conteúdo de um link nunca vira HTML.
const sections = computed(() => describeReport(props.report, t));
</script>

<template>
  <div class="space-y-4">
    <section v-for="section in sections" :key="section.section" class="space-y-2">
      <h3 class="text-sm font-semibold">{{ t(`share.sections.${section.section}`) }}</h3>
      <div v-for="(group, gi) in section.groups" :key="gi" class="space-y-1">
        <div v-if="group.title" class="text-dimmed text-xs font-medium">{{ group.title }}</div>
        <dl class="grid grid-cols-[minmax(0,12rem)_1fr] gap-x-3 gap-y-0.5 text-xs">
          <template v-for="row in group.rows" :key="row.key">
            <dt class="text-dimmed">{{ t(row.key) }}</dt>
            <dd class="font-mono break-words">{{ row.value }}</dd>
          </template>
        </dl>
      </div>
    </section>
  </div>
</template>
