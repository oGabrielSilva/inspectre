<script setup lang="ts">
// O cabeçalho do modal fica fixo e só o corpo rola: uma única área rolável,
// com o texto das licenças quebrando linha em vez de rolar de lado.
import { useI18n } from 'vue-i18n';

import { useThirdPartyNotices } from '@/composables/useThirdPartyNotices';

const { t } = useI18n();
const notices = useThirdPartyNotices();
</script>

<template>
  <UModal
    :title="t('shell.about.title')"
    :description="t('shell.about.description')"
    :ui="{ content: 'max-w-2xl', body: 'min-h-0 overflow-y-auto' }"
    @update:open="(open: boolean) => open && notices.load()"
  >
    <UButton
      icon="i-lucide-info"
      color="neutral"
      variant="link"
      :aria-label="t('shell.about.trigger')"
    />

    <template #body>
      <h3 class="mb-2 text-sm font-semibold">{{ t('shell.about.licenses') }}</h3>
      <pre
        v-if="notices.text.value"
        class="bg-muted rounded-md p-3 font-mono text-xs leading-relaxed break-words whitespace-pre-wrap"
        >{{ notices.text.value }}</pre>
      <p v-else-if="notices.failed.value" class="text-error text-sm">
        {{ t('shell.about.loadFailed') }}
      </p>
      <USkeleton v-else class="h-40 w-full" />
    </template>
  </UModal>
</template>
