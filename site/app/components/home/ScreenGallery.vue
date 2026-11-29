<script setup lang="ts">
import { SCREENS, screen, screenSrc, type ScreenId } from '~/utils/screens'

const { t } = useI18n()
const publicPath = usePublicPath()

const srcset = (id: ScreenId) => screen(id).widths.map(width => `${publicPath(screenSrc(id, width))} ${width}w`).join(', ')
</script>

<template>
  <section
    id="capturas"
    class="scroll-mt-20 border-t border-default"
  >
    <div class="mx-auto max-w-7xl px-4 py-20 sm:px-6 lg:py-28">
      <div class="max-w-2xl">
        <h2 class="text-3xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
          {{ t('screens.title') }}
        </h2>
        <p class="mt-4 text-lg text-toned">
          {{ t('screens.lead') }}
        </p>
      </div>
      <div class="mt-12 grid items-start gap-8 lg:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)]">
        <figure
          v-for="item in SCREENS"
          :key="item.id"
          :data-screen="item.id"
          class="flex flex-col gap-3"
        >
          <div class="border border-accented bg-elevated p-1.5">
            <img
              :src="publicPath(screenSrc(item.id, item.widths[0]))"
              :srcset="srcset(item.id)"
              :sizes="item.id === 'cpu' ? '(min-width: 1024px) 60vw, 100vw' : '(min-width: 1024px) 38vw, 100vw'"
              :alt="t(`screens.${item.id}.alt`)"
              :width="item.width"
              :height="item.height"
              loading="lazy"
              class="block h-auto w-full"
            >
          </div>
          <figcaption class="text-sm text-muted">
            {{ t(`screens.${item.id}.caption`) }}
          </figcaption>
        </figure>
      </div>
    </div>
  </section>
</template>
