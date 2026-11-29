<script setup lang="ts">
const { t } = useI18n()

const LIMITS = [
  { id: 'signing', icon: 'i-material-symbols-gpp-maybe-outline-rounded' },
  { id: 'spd', icon: 'i-material-symbols-memory-alt-outline-rounded' },
  { id: 'intelTimings', icon: 'i-material-symbols-timer-outline-rounded' },
  { id: 'viewer', icon: 'i-material-symbols-link-rounded' },
  { id: 'macos', icon: 'i-material-symbols-laptop-mac-outline-rounded' },
] as const
</script>

<template>
  <section
    id="limites"
    class="scroll-mt-20 border-t border-default bg-muted/40"
  >
    <div class="mx-auto grid max-w-7xl gap-10 px-4 py-20 sm:px-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] lg:py-28">
      <div>
        <h2 class="text-3xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
          {{ t('limits.title') }}
        </h2>
        <p class="mt-4 text-lg text-toned">
          {{ t('limits.lead') }}
        </p>
      </div>
      <ul class="grid gap-6 sm:grid-cols-2">
        <li
          v-for="limit in LIMITS"
          :key="limit.id"
          :data-limit="limit.id"
          class="border-l-2 border-warning pl-5"
        >
          <h3 class="flex items-center gap-2 text-lg font-bold text-highlighted">
            <UIcon
              :name="limit.icon"
              class="size-5 text-warning"
            />
            {{ t(`limits.items.${limit.id}.title`) }}
          </h3>
          <p class="mt-2 leading-relaxed text-toned">
            {{ t(`limits.items.${limit.id}.text`) }}
          </p>
        </li>
      </ul>
    </div>
  </section>
</template>
