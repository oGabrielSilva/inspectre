<script setup lang="ts">
// Page that opens a share link from the app: https://ogabrielsilva.github.io/inspectre/r/#v1.<report>
// The report travels after the "#", which the browser never sends to the server; it is decoded and validated here,
// in the browser, by the app's own code (report-viewer), and every value is rendered as plain text.
import { describeReport, openReportLink, reportTranslator, type SharedView } from '~/utils/report-viewer'

type State
  = | { kind: 'loading' }
    | { kind: 'empty' }
    | { kind: 'error', code: string }
    | { kind: 'ok', report: SharedView }

const { t, locale } = useI18n()
const localePath = useLocalePath()

useSeoMeta({
  title: () => t('meta.report.title'),
  description: () => t('meta.report.description'),
  // A shared report is someone's machine: never indexed, never in the sitemap.
  robots: 'noindex, nofollow',
  referrer: 'no-referrer',
})

const state = ref<State>({ kind: 'loading' })

const ERROR_KEYS: Record<string, string> = {
  'format': 'format',
  'version': 'version',
  'corrupt': 'corrupt',
  'too-large': 'tooLarge',
  'invalid': 'invalid',
  'unsupported': 'unsupported',
}

const route = useRoute()
const router = useRouter()

async function read() {
  // The router may still be settling the first navigation on mount: the route and the address bar both carry the
  // fragment once it is ready.
  const hash = (route.hash || window.location.hash).replace(/^#/, '')
  if (!hash) {
    state.value = { kind: 'empty' }
    return
  }
  const result = await openReportLink(hash)
  state.value = result.ok ? { kind: 'ok', report: result.report } : { kind: 'error', code: result.code }
}

onMounted(async () => {
  await router.isReady()
  void read()
  window.addEventListener('hashchange', read)
})
watch(() => route.hash, () => void read())
onBeforeUnmount(() => window.removeEventListener('hashchange', read))

const sections = computed(() =>
  state.value.kind === 'ok' ? describeReport(state.value.report, reportTranslator(locale.value)) : [],
)
const label = (key: string) => reportTranslator(locale.value)(key)
const errorKey = computed(() =>
  state.value.kind === 'error' ? (ERROR_KEYS[state.value.code] ?? 'invalid') : 'empty',
)
</script>

<template>
  <div class="mx-auto max-w-5xl px-4 py-16 sm:px-6 lg:py-24">
    <h1 class="text-4xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
      {{ t('report.title') }}
    </h1>
    <p class="mt-4 max-w-2xl text-lg text-toned">
      {{ t('report.lead') }}
    </p>

    <UAlert
      data-self-reported
      class="mt-8"
      color="warning"
      variant="subtle"
      icon="i-material-symbols-info-outline-rounded"
      :title="t('report.selfReported')"
      :description="t('report.selfReportedText')"
      :ui="{ title: 'text-base font-bold' }"
    />

    <!-- No <noscript>: Vue cannot hydrate it. The prerendered page shows this state, so without JavaScript the
         visitor reads why nothing opens. -->
    <div
      v-if="state.kind === 'loading'"
      data-report-state="loading"
      class="mt-8 space-y-1"
    >
      <p class="text-toned">
        {{ t('report.loading') }}
      </p>
      <p class="text-sm text-muted">
        {{ t('report.noscript') }}
      </p>
    </div>

    <UAlert
      v-else-if="state.kind === 'empty' || state.kind === 'error'"
      :data-report-state="state.kind"
      :data-report-error="errorKey"
      class="mt-8"
      color="error"
      variant="outline"
      icon="i-material-symbols-link-off-rounded"
      :title="t(`report.errors.${errorKey}.title`)"
      :description="t(`report.errors.${errorKey}.text`)"
    />

    <div
      v-else
      data-report-state="ok"
      class="mt-8 space-y-6"
    >
      <p class="text-sm text-toned">
        {{ t('report.generated', { date: state.report.generatedOn, version: state.report.appVersion }) }}
        {{ state.report.identifiersIncluded ? t('report.identifiersIncluded') : t('report.identifiersHidden') }}
      </p>

      <UCard
        v-for="section in sections"
        :key="section.section"
        :data-report-section="section.section"
      >
        <template #header>
          <h2 class="text-lg font-bold text-highlighted">
            {{ label(`share.sections.${section.section}`) }}
          </h2>
        </template>
        <div class="space-y-5">
          <div
            v-for="(group, index) in section.groups"
            :key="index"
          >
            <h3
              v-if="group.title"
              class="mb-2 text-sm font-bold text-default"
            >
              {{ group.title }}
            </h3>
            <dl class="grid gap-x-6 gap-y-1 text-sm sm:grid-cols-[minmax(0,14rem)_1fr]">
              <template
                v-for="row in group.rows"
                :key="row.key"
              >
                <dt class="text-muted">
                  {{ label(row.key) }}
                </dt>
                <dd class="font-mono break-words text-default">
                  {{ row.value }}
                </dd>
              </template>
            </dl>
          </div>
        </div>
      </UCard>
    </div>

    <p class="mt-10 max-w-2xl text-sm text-muted">
      {{ t('report.privacy') }}
    </p>

    <div class="mt-10 flex flex-wrap items-center gap-4 border-t border-default pt-8">
      <p class="text-toned">
        {{ t('report.cta') }}
      </p>
      <UButton
        :to="`${localePath('/')}#download`"
        icon="i-material-symbols-download-rounded"
      >
        {{ t('report.download') }}
      </UButton>
    </div>
  </div>
</template>
