<script setup lang="ts">
import InlineText from '~/components/changelog/InlineText.vue'
import FileList from '~/components/shared/FileList.vue'
import { browserPlatform } from '~/utils/platform'
import { platformOf } from '~/utils/platforms'
import { highlights } from '~/utils/release-notes'
import type { PlatformId, Release } from '~~/shared/utils/releases'
import { megabytes } from '~~/shared/utils/seo'
import { RELEASES_PAGE } from '~~/shared/utils/site'

const props = defineProps<{ release: Release | null }>()
const { t, locale } = useI18n()
const localePath = useLocalePath()

// The static HTML recommends Windows x64; after the page loads, the browser says which system the visitor is on.
// undefined = not checked yet, null = a system Inspectre has no installer for (macOS, phones).
const detected = ref<PlatformId | null | undefined>(undefined)
onMounted(async () => {
  detected.value = await browserPlatform()
})

const recommended = computed(() => {
  const installers = props.release?.installers ?? []
  const platform = detected.value ?? 'windows-x64'
  return installers.find(i => i.platform === platform) ?? installers[0] ?? null
})

const published = computed(() => props.release
  ? new Intl.DateTimeFormat(locale.value, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(props.release.publishedAt))
  : '')

const news = computed(() => props.release ? highlights(props.release.notes, 4) : [])
const notesLink = computed(() => `${localePath('releases')}#v${props.release?.version}`)

const REQUIREMENTS = [
  { key: 'windows', icon: 'i-material-symbols-desktop-windows-outline-rounded' },
  { key: 'webview', icon: 'i-material-symbols-web-outline-rounded' },
  { key: 'linux', icon: 'i-material-symbols-terminal-rounded' },
  { key: 'admin', icon: 'i-material-symbols-shield-person-outline-rounded' },
  { key: 'advanced', icon: 'i-material-symbols-tune-rounded' },
] as const
</script>

<template>
  <section
    id="download"
    class="scroll-mt-20 border-t border-default"
  >
    <div class="mx-auto max-w-7xl px-4 py-20 sm:px-6 lg:py-28">
      <div class="max-w-2xl">
        <h2 class="text-3xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
          {{ t('download.title') }}
        </h2>
        <p class="mt-4 text-lg text-toned">
          {{ t('download.lead') }}
        </p>
      </div>

      <template v-if="release && recommended">
        <div class="mt-12 grid gap-6 lg:grid-cols-2">
          <div class="flex flex-col gap-6 border border-primary/50 bg-elevated/40 p-6 sm:p-8">
            <div>
              <p class="text-sm font-medium text-primary">
                {{ t('download.recommended') }}
              </p>
              <p class="mt-2 flex items-center gap-2 text-2xl font-bold text-highlighted">
                <UIcon
                  :name="platformOf(recommended.platform).icon"
                  class="size-7 text-primary"
                />
                {{ t(`download.platforms.${platformOf(recommended.platform).key}`) }}
              </p>
              <p
                v-if="detected !== undefined"
                data-detected
                class="mt-2 text-sm text-muted"
              >
                {{ detected
                  ? t('download.detected', { platform: t(`download.platforms.${platformOf(detected).key}`) })
                  : t('download.undetected') }}
              </p>
            </div>
            <div class="flex flex-col gap-2">
              <UButton
                data-recommended
                :href="recommended.url"
                size="xl"
                icon="i-material-symbols-download-rounded"
                class="w-fit px-6 py-3.5 text-base font-bold"
              >
                {{ t('download.button', { kind: t(`download.kinds.${recommended.kind}`) }) }}
              </UButton>
              <p class="text-sm text-muted tabular-nums">
                {{ t('download.meta', { version: release.version, size: megabytes(recommended.size), date: published }) }}
              </p>
            </div>
            <div data-requirements>
              <h3 class="text-sm font-bold text-highlighted">
                {{ t('download.requirements.title') }}
              </h3>
              <ul class="mt-3 flex flex-col gap-2.5 text-sm text-toned">
                <li
                  v-for="requirement in REQUIREMENTS"
                  :key="requirement.key"
                  class="flex gap-2.5"
                >
                  <UIcon
                    :name="requirement.icon"
                    class="mt-0.5 size-4 shrink-0 text-primary"
                  />
                  <span><InlineText :text="t(`download.requirements.${requirement.key}`)" /></span>
                </li>
              </ul>
            </div>
          </div>

          <div
            data-whats-new
            class="flex flex-col border border-default p-6 sm:p-8"
          >
            <h3 class="text-xl font-bold text-highlighted">
              {{ t('download.whatsNew', { version: release.version }) }}
            </h3>
            <ul class="mt-5 flex flex-1 flex-col gap-4">
              <li
                v-for="(item, index) in news"
                :key="index"
                class="border-l-2 border-primary pl-4"
              >
                <p
                  v-if="item.section"
                  class="text-xs font-bold tracking-wide text-primary uppercase"
                >
                  {{ item.section }}
                </p>
                <p class="mt-1 text-sm leading-relaxed text-toned">
                  <InlineText :text="item.text" />
                </p>
              </li>
            </ul>
            <div class="mt-6 flex flex-wrap gap-2">
              <UButton
                data-release-notes-link
                :to="notesLink"
                variant="outline"
                color="neutral"
                icon="i-material-symbols-description-outline-rounded"
              >
                {{ t('download.notesLink') }}
              </UButton>
              <UButton
                data-all-releases-link
                :to="localePath('releases')"
                variant="ghost"
                color="neutral"
                icon="i-material-symbols-history-rounded"
              >
                {{ t('download.allLink') }}
              </UButton>
            </div>
          </div>
        </div>

        <h3 class="mt-16 mb-4 text-2xl font-bold text-highlighted">
          {{ t('download.files.title', { version: release.version }) }}
        </h3>
        <FileList :installers="release.installers" />
        <div class="mt-4 flex flex-col gap-2 text-sm text-muted">
          <p>{{ t('download.files.verify') }}</p>
          <code class="w-fit max-w-full overflow-x-auto bg-elevated px-3 py-2 font-mono text-xs text-highlighted">Get-FileHash .\{{ release.installers[0]?.name }} -Algorithm SHA256</code>
        </div>

        <div
          data-exe-msi
          class="mt-16 grid gap-6 border-t border-default pt-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)]"
        >
          <h3 class="text-2xl font-bold text-highlighted">
            {{ t('download.exeMsi.title') }}
          </h3>
          <ul class="grid gap-6 sm:grid-cols-3">
            <li
              v-for="key in ['exe', 'msi', 'portable']"
              :key="key"
              class="leading-relaxed text-toned"
            >
              {{ t(`download.exeMsi.${key}`) }}
            </li>
          </ul>
        </div>
      </template>

      <div
        v-else
        class="mt-12 max-w-2xl border-l-2 border-warning pl-5"
      >
        <p class="text-toned">
          {{ t('download.empty') }}
        </p>
        <UButton
          :href="RELEASES_PAGE"
          class="mt-4"
          variant="outline"
          color="neutral"
          icon="i-material-symbols-arrow-outward-rounded"
        >
          {{ t('download.emptyLink') }}
        </UButton>
      </div>

      <p class="mt-10 flex max-w-3xl items-start gap-2 text-sm text-muted">
        <UIcon
          name="i-material-symbols-info-outline-rounded"
          class="mt-0.5 size-4 shrink-0"
        />
        {{ t('download.smartscreen') }}
      </p>
    </div>
  </section>
</template>
