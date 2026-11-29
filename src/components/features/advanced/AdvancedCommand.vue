<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';

import AppButton from '@/components/ui/AppButton.vue';
import { logger } from '@/utils/logger';

const props = defineProps<{
  command: string;
}>();

const { t } = useI18n();
const copied = ref(false);

async function copy() {
  try {
    await navigator.clipboard.writeText(props.command);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
  } catch (err) {
    logger.warn('falha ao copiar comando', err);
  }
}
</script>

<template>
  <div class="bg-elevated flex items-center justify-between gap-2 rounded-md px-3 py-2">
    <code class="font-mono text-xs select-all">{{ command }}</code>
    <AppButton
      :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
      :label="copied ? t('advanced.install.copied') : t('advanced.install.copy')"
      color="neutral"
      variant="ghost"
      size="xs"
      @click="copy"
    />
  </div>
</template>
