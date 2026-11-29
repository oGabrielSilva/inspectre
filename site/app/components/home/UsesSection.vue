<script setup lang="ts">
const { t } = useI18n()

const USES = [
  { id: 'memory', icon: 'i-material-symbols-memory-alt-outline-rounded' },
  { id: 'windows11', icon: 'i-material-symbols-verified-user-outline-rounded' },
  { id: 'gpu', icon: 'i-material-symbols-sports-esports-outline-rounded' },
  { id: 'bench', icon: 'i-material-symbols-speed-outline-rounded' },
  { id: 'help', icon: 'i-material-symbols-forum-outline-rounded' },
] as const
</script>

<template>
  <section
    id="para-que-serve"
    class="scroll-mt-20"
  >
    <div class="mx-auto max-w-7xl px-4 py-20 sm:px-6 lg:py-28">
      <div class="max-w-2xl">
        <h2 class="text-3xl font-extrabold tracking-tight text-highlighted sm:text-5xl">
          {{ t('uses.title') }}
        </h2>
        <p class="mt-4 text-lg text-toned">
          {{ t('uses.lead') }}
        </p>
      </div>
      <ul class="mt-12 grid gap-px border border-default bg-(--ui-border) sm:grid-cols-2">
        <li
          v-for="use in USES"
          :key="use.id"
          class="flex gap-4 bg-default p-6 sm:p-8"
        >
          <UIcon
            :name="use.icon"
            class="size-7 shrink-0 text-primary"
          />
          <div>
            <h3 class="text-lg font-bold text-highlighted">
              {{ t(`uses.items.${use.id}.title`) }}
            </h3>
            <p class="mt-2 leading-relaxed text-toned">
              {{ t(`uses.items.${use.id}.text`) }}
            </p>
          </div>
        </li>
      </ul>
    </div>
  </section>
</template>
