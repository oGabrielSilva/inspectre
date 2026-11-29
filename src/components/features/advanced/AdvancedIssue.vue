<script setup lang="ts">
import { onMounted } from 'vue';
import { useI18n } from 'vue-i18n';

import type { SectionIssue } from '@/shared/generated/SectionIssue';
import { logger } from '@/utils/logger';

const props = defineProps<{
  issue: SectionIssue;
}>();

const { t } = useI18n();

// O detalhe técnico (HRESULT, caminho da DLL, nome do módulo) vai só para o
// log; a tela mostra a explicação traduzida do código.
onMounted(() => logger.info('modo avançado: seção sem dados', props.issue));
</script>

<template>
  <UAlert
    :color="issue.code === 'unsupported' ? 'neutral' : 'warning'"
    variant="subtle"
    icon="i-lucide-info"
    :title="t(`advanced.issue.${issue.code}`)"
  />
</template>
