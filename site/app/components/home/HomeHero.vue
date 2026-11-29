<script setup lang="ts">
import KeepHyphens from '~/components/shared/KeepHyphens.vue'
import type { Release } from '~~/shared/utils/releases'
import { primaryDownload } from '~~/shared/utils/releases'
import { megabytes } from '~~/shared/utils/seo'
import { REPO_URL } from '~~/shared/utils/site'

const props = defineProps<{ release: Release | null }>()
const { t } = useI18n()
const publicPath = usePublicPath()

// The main button downloads the Windows x64 installer directly; the other installers are in the download section.
const windows = computed(() => props.release?.installers.find(i => i.platform === 'windows-x64' && i.kind === 'exe') ?? null)
const href = computed(() => primaryDownload(props.release))
</script>

<template>
  <section class="relative overflow-hidden border-b border-default">
    <div class="mx-auto grid max-w-7xl items-center gap-12 px-4 pt-14 pb-16 sm:px-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)] lg:pt-24 lg:pb-24">
      <div class="flex flex-col gap-7">
        <p class="flex items-center gap-2 text-sm font-medium text-primary">
          <UIcon
            name="i-material-symbols-code-rounded"
            class="size-5"
          />
          {{ t('hero.eyebrow') }}
        </p>
        <h1 class="text-balance text-[2.15rem] leading-[1.05] font-extrabold tracking-[-0.03em] text-highlighted sm:text-6xl">
          <KeepHyphens :text="t('hero.title')" />
        </h1>
        <p class="max-w-[36rem] text-lg leading-relaxed text-toned">
          <KeepHyphens :text="t('hero.lead')" />
        </p>
        <div class="flex flex-wrap items-start gap-4">
          <div class="flex flex-col gap-2">
            <UButton
              data-primary-download
              :href="href"
              size="xl"
              :icon="windows ? 'i-material-symbols-download-rounded' : 'i-material-symbols-open-in-new-rounded'"
              class="w-fit px-6 py-3.5 text-base font-bold"
            >
              {{ windows ? t('hero.download') : t('hero.fallback') }}
            </UButton>
            <p class="text-sm text-muted tabular-nums">
              {{ windows && release
                ? t('hero.downloadMeta', { version: release.version, size: megabytes(windows.size) })
                : t('hero.fallbackMeta') }}
            </p>
          </div>
          <UButton
            :href="REPO_URL"
            size="xl"
            variant="outline"
            color="neutral"
            icon="i-material-symbols-code-rounded"
            class="px-5 py-3.5 text-base"
          >
            {{ t('hero.source') }}
          </UButton>
        </div>
        <ULink
          to="#download"
          class="flex w-fit items-center gap-1.5 text-sm text-muted hover:text-highlighted"
        >
          <UIcon
            name="i-material-symbols-arrow-downward-rounded"
            class="size-4"
          />
          {{ t('hero.otherPlatforms') }}
        </ULink>
      </div>

      <div class="border border-accented bg-elevated p-1.5 shadow-[0_30px_80px_-30px_color-mix(in_oklab,var(--ui-primary)_45%,transparent)]">
        <img
          :src="publicPath('/screens/cpu-1600.webp')"
          :srcset="`${publicPath('/screens/cpu-800.webp')} 800w, ${publicPath('/screens/cpu-1600.webp')} 1600w`"
          sizes="(min-width: 1024px) 55vw, 100vw"
          :alt="t('screens.cpu.alt')"
          width="1600"
          height="840"
          fetchpriority="high"
          class="block h-auto w-full"
        >
      </div>
    </div>
  </section>
</template>
