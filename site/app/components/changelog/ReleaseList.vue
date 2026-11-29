<script setup lang="ts">
import ReleaseNotes from '~/components/changelog/ReleaseNotes.vue'
import FileList from '~/components/shared/FileList.vue'
import type { Release } from '~~/shared/utils/releases'
import { latestStable } from '~~/shared/utils/releases'
import { RELEASES_PAGE } from '~~/shared/utils/site'

const props = defineProps<{ releases: Release[] }>()
const { t, locale } = useI18n()
const date = (iso: string) => new Intl.DateTimeFormat(locale.value, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(iso))

const latest = computed(() => latestStable(props.releases)?.version)
const badge = (release: Release) => release.prerelease
  ? { label: t('releases.prerelease'), color: 'warning' as const, variant: 'outline' as const }
  : release.version === latest.value
    ? { label: t('releases.latest'), color: 'primary' as const, variant: 'solid' as const }
    : undefined
</script>

<template>
  <ol
    v-if="releases.length"
    class="flex flex-col"
  >
    <li
      v-for="release in releases"
      :id="`v${release.version}`"
      :key="release.tag"
      :data-release="release.version"
      class="scroll-mt-20 grid gap-4 border-t border-default py-12 md:grid-cols-[11rem_minmax(0,1fr)] md:gap-8"
    >
      <div class="flex flex-row flex-wrap items-center gap-3 md:flex-col md:items-start">
        <time
          :datetime="release.publishedAt"
          class="text-sm text-muted tabular-nums"
        >{{ date(release.publishedAt) }}</time>
        <UBadge
          v-if="badge(release)"
          v-bind="badge(release)"
        />
      </div>
      <article class="min-w-0">
        <h2 class="text-3xl font-extrabold tracking-tight text-highlighted">
          Inspectre {{ release.version }}
        </h2>
        <ReleaseNotes
          :notes="release.notes"
          class="mt-4"
        />
        <h3 class="mt-8 mb-3 text-sm font-bold text-highlighted">
          {{ t('releases.files') }}
        </h3>
        <FileList
          v-if="release.installers.length"
          :installers="release.installers"
        />
        <p
          v-else
          class="text-sm text-muted"
        >
          {{ t('releases.noFiles') }}
        </p>
      </article>
    </li>
  </ol>

  <div
    v-else
    class="border border-dashed border-accented p-8 sm:p-12"
  >
    <UIcon
      name="i-material-symbols-cloud-off-outline-rounded"
      class="size-8 text-primary"
    />
    <h2 class="mt-4 text-2xl font-extrabold tracking-tight text-highlighted">
      {{ t('releases.emptyTitle') }}
    </h2>
    <p class="mt-2 max-w-xl text-toned">
      {{ t('releases.emptyText') }}
    </p>
    <UButton
      :href="RELEASES_PAGE"
      class="mt-6"
      icon="i-material-symbols-arrow-outward-rounded"
    >
      {{ t('releases.emptyButton') }}
    </UButton>
  </div>
</template>
