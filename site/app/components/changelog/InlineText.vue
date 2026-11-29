<script setup lang="ts">
import { inlineParts } from '~/utils/release-notes'

// One line of release notes: plain text, inline code and http(s) links. Text only, escaped by Vue (no v-html).
const props = defineProps<{ text: string }>()
const parts = computed(() => inlineParts(props.text))
</script>

<template>
  <template
    v-for="(part, index) in parts"
    :key="index"
  >
    <a
      v-if="part.href"
      :href="part.href"
      class="break-all text-primary hover:underline"
    >{{ part.text }}</a>
    <code
      v-else-if="part.code"
      class="bg-elevated px-[0.2em] font-mono text-[0.9em] text-highlighted"
    >{{ part.text }}</code>
    <span
      v-else
    >{{ part.text }}</span>
  </template>
</template>
