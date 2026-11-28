<script setup lang="ts">
// Renders a text where hyphenated words (placa-mãe, CPU-Z) never break at the hyphen. The characters stay the
// same, so search engines and screen readers read the plain text.
const props = defineProps<{ text: string }>()
const parts = computed(() => props.text.split(/(\S*\S-\S\S*)/).filter(Boolean))
</script>

<template>
  <template
    v-for="(part, index) in parts"
    :key="index"
  >
    <span
      v-if="/\S-\S/.test(part)"
      class="whitespace-nowrap"
    >{{ part }}</span>
    <span
      v-else
    >{{ part }}</span>
  </template>
</template>
