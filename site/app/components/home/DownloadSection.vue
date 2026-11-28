<script setup lang="ts">
import type { Installer, PlatformId, Release } from '~~/shared/utils/releases'
import { megabytes } from '~~/shared/utils/seo'
import { RELEASES_PAGE } from '~~/shared/utils/site'

const props = defineProps<{ release: Release | null }>()
const { t, locale } = useI18n()

const PLATFORMS: { id: PlatformId, key: string, icon: string }[] = [
  { id: 'windows-x64', key: 'windowsX64', icon: 'i-material-symbols-desktop-windows-outline-rounded' },
  { id: 'windows-arm64', key: 'windowsArm64', icon: 'i-material-symbols-laptop-windows-outline-rounded' },
  { id: 'linux', key: 'linux', icon: 'i-material-symbols-terminal-rounded' },
]

const groups = computed(() => PLATFORMS
  .map(platform => ({ ...platform, installers: props.release?.installers.filter(i => i.platform === platform.id) ?? [] }))
  .filter(group => group.installers.length > 0))

const published = computed(() => props.release
  ? new Intl.DateTimeFormat(locale.value, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(props.release.publishedAt))
  : '')

const label = (installer: Installer) => t(`download.kinds.${installer.kind}`)
</script>

<template>
  <section
    id="download"
    class="scroll-mt-20 border-t border-default"
  >
    <div class="mx-auto max-w-7xl px-4 py-20 sm:px-6 lg:py-28">
      <div class="flex flex-col gap-6 md:flex-row md:items-end md:justify-between">
        <div class="max-w-2xl">
          <h2 class="text-3xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
            {{ t('download.title') }}
          </h2>
          <p class="mt-4 text-lg text-toned">
            {{ t('download.lead') }}
          </p>
          <p
            v-if="release"
            data-release-version
            class="mt-3 text-sm text-muted tabular-nums"
          >
            {{ t('download.version', { version: release.version, date: published }) }}
          </p>
        </div>
        <div class="flex flex-wrap gap-2">
          <UButton
            v-if="release"
            :href="release.htmlUrl"
            variant="outline"
            color="neutral"
            icon="i-material-symbols-description-outline-rounded"
          >
            {{ t('download.notes') }}
          </UButton>
          <UButton
            :href="RELEASES_PAGE"
            variant="ghost"
            color="neutral"
            icon="i-material-symbols-history-rounded"
          >
            {{ t('download.all') }}
          </UButton>
        </div>
      </div>

      <div
        v-if="groups.length > 0"
        class="mt-12 grid gap-6 lg:grid-cols-3"
      >
        <div
          v-for="group in groups"
          :key="group.id"
          :data-platform="group.id"
          class="border border-default bg-elevated/40 p-6"
        >
          <h3 class="flex items-center gap-2 text-xl font-bold text-highlighted">
            <UIcon
              :name="group.icon"
              class="size-6 text-primary"
            />
            {{ t(`download.platforms.${group.key}`) }}
          </h3>
          <ul class="mt-5 flex flex-col gap-2">
            <li
              v-for="installer in group.installers"
              :key="installer.name"
            >
              <a
                :href="installer.url"
                class="flex items-center justify-between gap-4 border border-default bg-default px-4 py-3 hover:border-primary focus-visible:outline-2 focus-visible:outline-primary"
              >
                <span class="flex items-center gap-2 font-medium text-highlighted">
                  <UIcon
                    name="i-material-symbols-download-rounded"
                    class="size-5 text-primary"
                  />
                  {{ label(installer) }}
                </span>
                <span class="shrink-0 whitespace-nowrap text-sm text-muted tabular-nums">{{ megabytes(installer.size) }}</span>
              </a>
            </li>
          </ul>
        </div>
      </div>
      <p
        v-else
        class="mt-12 max-w-2xl border-l-2 border-warning pl-5 text-toned"
      >
        {{ t('download.empty') }}
      </p>

      <p class="mt-8 flex max-w-3xl items-start gap-2 text-sm text-muted">
        <UIcon
          name="i-material-symbols-info-outline-rounded"
          class="mt-0.5 size-4 shrink-0"
        />
        {{ t('download.smartscreen') }}
      </p>
    </div>
  </section>
</template>
