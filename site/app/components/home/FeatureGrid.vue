<script setup lang="ts">
const { t } = useI18n()

// One entry per tab of the app, in the app's order.
const FEATURES = [
  { id: 'cpu', icon: 'i-material-symbols-memory-outline' },
  { id: 'mainboard', icon: 'i-material-symbols-developer-board-outline' },
  { id: 'memory', icon: 'i-material-symbols-memory-alt-outline-rounded' },
  { id: 'graphics', icon: 'i-material-symbols-monitor-outline-rounded' },
  { id: 'bench', icon: 'i-material-symbols-speed-outline-rounded' },
  { id: 'report', icon: 'i-material-symbols-ios-share-rounded' },
  { id: 'advanced', icon: 'i-material-symbols-tune-rounded' },
  { id: 'capture', icon: 'i-material-symbols-photo-camera-outline-rounded' },
] as const
</script>

<template>
  <section
    id="o-que-mostra"
    class="scroll-mt-20 border-t border-default bg-muted/40"
  >
    <div class="mx-auto max-w-7xl px-4 py-20 sm:px-6 lg:py-28">
      <div class="max-w-2xl">
        <h2 class="text-3xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
          {{ t('features.title') }}
        </h2>
        <p class="mt-4 text-lg text-toned">
          {{ t('features.lead') }}
        </p>
      </div>
      <ul class="mt-12 grid gap-6 sm:grid-cols-2 xl:grid-cols-4">
        <li
          v-for="feature in FEATURES"
          :key="feature.id"
          :data-feature="feature.id"
          class="border border-default bg-default p-6"
        >
          <div class="flex items-center gap-3">
            <span class="flex size-10 items-center justify-center bg-primary text-inverted">
              <UIcon
                :name="feature.icon"
                class="size-6"
              />
            </span>
            <h3 class="text-xl font-bold text-highlighted">
              {{ t(`features.items.${feature.id}.title`) }}
            </h3>
          </div>
          <p class="mt-4 leading-relaxed text-toned">
            {{ t(`features.items.${feature.id}.text`) }}
          </p>
        </li>
      </ul>
    </div>
  </section>
</template>
