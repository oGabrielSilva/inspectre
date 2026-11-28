<script setup lang="ts">
import { platformOf } from '~/utils/platforms'
import type { Installer } from '~~/shared/utils/releases'
import { megabytes } from '~~/shared/utils/seo'

// Every installer of one release: platform, file name, size, SHA-256 and a direct download (same tab: GitHub serves
// the file as an attachment, so the page stays open).
defineProps<{ installers: Installer[] }>()
const { t } = useI18n()

const copied = ref<string | null>(null)
async function copy(hash: string) {
  try {
    await navigator.clipboard.writeText(hash)
    copied.value = hash
    setTimeout(() => {
      copied.value = copied.value === hash ? null : copied.value
    }, 2000)
  }
  catch {
    copied.value = null
  }
}
</script>

<template>
  <ul class="flex flex-col border border-default">
    <li
      v-for="installer in installers"
      :key="installer.name"
      data-file
      class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-2 border-b border-default px-4 py-3 last:border-b-0 md:grid-cols-[12rem_minmax(0,1fr)_5rem_auto]"
    >
      <div class="flex items-center gap-2 font-medium text-highlighted">
        <UIcon
          :name="platformOf(installer.platform).icon"
          class="size-5 shrink-0 text-primary"
        />
        <span>{{ t(`download.platforms.${platformOf(installer.platform).key}`) }}</span>
      </div>
      <div class="col-span-2 row-start-2 flex min-w-0 flex-col gap-1 md:col-span-1 md:row-start-auto">
        <span class="text-sm text-toned">{{ t(`download.kinds.${installer.kind}`) }}</span>
        <span class="truncate font-mono text-xs text-muted">{{ installer.name }}</span>
        <span
          v-if="installer.sha256"
          class="flex min-w-0 items-center gap-1"
        >
          <span class="shrink-0 font-mono text-xs text-dimmed">SHA-256</span>
          <code
            class="truncate font-mono text-xs text-muted"
            :title="installer.sha256"
          >{{ installer.sha256 }}</code>
          <UButton
            size="xs"
            variant="ghost"
            color="neutral"
            :icon="copied === installer.sha256 ? 'i-material-symbols-check-rounded' : 'i-material-symbols-content-copy-outline-rounded'"
            :aria-label="copied === installer.sha256 ? t('download.files.copied') : t('download.files.copy', { name: installer.name })"
            @click="copy(installer.sha256)"
          />
        </span>
        <span
          v-else
          class="text-xs text-dimmed"
        >{{ t('download.files.noHash') }}</span>
      </div>
      <span class="hidden text-right text-sm text-muted tabular-nums md:block">{{ megabytes(installer.size) }}</span>
      <UButton
        :href="installer.url"
        icon="i-material-symbols-download-rounded"
        variant="outline"
        color="neutral"
        :aria-label="t('download.files.downloadFile', { name: installer.name })"
        class="justify-self-end"
      >
        <span class="tabular-nums md:hidden">{{ megabytes(installer.size) }}</span>
        <span class="hidden md:inline">{{ t('download.files.download') }}</span>
      </UButton>
    </li>
  </ul>
</template>
