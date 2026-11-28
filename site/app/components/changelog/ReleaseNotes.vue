<script setup lang="ts">
import InlineText from '~/components/changelog/InlineText.vue'
import { noteBlocks } from '~/utils/release-notes'

// Release notes written on GitHub (the CHANGELOG section of the version), shown as text: never as HTML.
const props = defineProps<{ notes: string }>()
const { t } = useI18n()
const blocks = computed(() => noteBlocks(props.notes))
</script>

<template>
  <div
    v-if="blocks.length"
    class="flex flex-col gap-3 leading-relaxed text-toned"
  >
    <template
      v-for="(block, index) in blocks"
      :key="index"
    >
      <h3
        v-if="block.kind === 'heading'"
        class="pt-3 font-bold text-highlighted"
      >
        {{ block.text }}
      </h3>
      <ul
        v-else-if="block.kind === 'list'"
        class="flex list-disc flex-col gap-1.5 pl-5 marker:text-primary"
      >
        <li
          v-for="(item, i) in block.items"
          :key="i"
        >
          <InlineText :text="item" />
        </li>
      </ul>
      <p v-else>
        <InlineText :text="block.text" />
      </p>
    </template>
  </div>
  <p
    v-else
    class="text-muted"
  >
    {{ t('releases.noNotes') }}
  </p>
</template>
