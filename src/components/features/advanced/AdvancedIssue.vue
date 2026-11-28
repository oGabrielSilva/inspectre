<script setup lang="ts">
import { useI18n } from 'vue-i18n';

import type { SectionIssue } from '@/shared/generated/SectionIssue';

defineProps<{
  issue: SectionIssue;
}>();

const { t } = useI18n();
</script>

<template>
  <UAlert
    :color="issue.code === 'unsupported' ? 'neutral' : 'warning'"
    variant="subtle"
    icon="i-lucide-info"
    :title="t(`advanced.issue.${issue.code}`)"
    :description="issue.detail"
  />
</template>
