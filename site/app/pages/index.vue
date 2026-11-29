<script setup lang="ts">
import { releases } from '#releases'
// Explicit imports: the Vitest Nuxt runtime does not resolve un-prefixed component names (components.pathPrefix).
import DownloadSection from '~/components/home/DownloadSection.vue'
import FaqSection from '~/components/home/FaqSection.vue'
import FeatureGrid from '~/components/home/FeatureGrid.vue'
import HomeHero from '~/components/home/HomeHero.vue'
import LimitsSection from '~/components/home/LimitsSection.vue'
import ScreenGallery from '~/components/home/ScreenGallery.vue'
import UsesSection from '~/components/home/UsesSection.vue'
import { FAQ_IDS, faqKeys } from '~/utils/faq'
import { SCREENS, screenSrc } from '~/utils/screens'
import { latestStable } from '~~/shared/utils/releases'
import { absoluteUrl, faqPageJsonLd, softwareApplicationJsonLd, websiteJsonLd } from '~~/shared/utils/seo'

const { t, locale } = useI18n()
const release = latestStable(releases)

usePageSeo({
  titleKey: 'meta.title',
  descriptionKey: 'meta.description',
  jsonLd: () => [
    websiteJsonLd(locale.value),
    softwareApplicationJsonLd({
      description: t('meta.description'),
      locale: locale.value,
      release,
      screenshots: SCREENS.map(screen => absoluteUrl(screenSrc(screen.id, screen.widths[0]))),
    }),
    faqPageJsonLd(FAQ_IDS.map(id => ({ question: t(faqKeys(id).question), answer: t(faqKeys(id).answer) }))),
  ],
})
</script>

<template>
  <div>
    <HomeHero :release="release" />
    <UsesSection />
    <FeatureGrid />
    <ScreenGallery />
    <LimitsSection />
    <DownloadSection :release="release" />
    <FaqSection />
  </div>
</template>
