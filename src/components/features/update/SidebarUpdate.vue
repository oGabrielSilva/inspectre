<script setup lang="ts">
// Rodapé do menu lateral: versão do app e aviso de versão nova. Só avisa;
// baixar e instalar fica com o usuário, pela página da release.
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import { useFeedback } from '@/composables/useFeedback';
import { useUpdateCheck } from '@/composables/useUpdateCheck';

const props = defineProps<{ collapsed: boolean }>();

const { t } = useI18n();
const feedback = useFeedback();
const update = useUpdateCheck();

const popoverOpen = ref(false);

onMounted(() => {
  void update.init();
});

function onPopoverOpen(open: boolean) {
  popoverOpen.value = open;
  if (open) void update.checkNow();
}

async function onOpenRelease() {
  if (!(await update.openRelease())) feedback.error({ code: 'internal' });
}

// Recolhido, o ícone é o único sinal: o rótulo diz se há versão nova.
const checkLabel = computed(() =>
  props.collapsed && update.available.value
    ? t('shell.update.availableBadge', { version: update.available.value.version })
    : t('shell.update.check'),
);

const status = computed(() => {
  if (update.checking.value) return { tone: 'muted', text: t('shell.update.checking') };
  const result = update.result.value;
  if (!result) return null;
  switch (result.kind) {
    case 'upToDate':
      return { tone: 'muted', text: t('shell.update.upToDate', { version: update.version.value }) };
    case 'available':
      return { tone: 'primary', text: t('shell.update.available', { version: result.version }) };
    case 'error':
      return { tone: 'error', text: t(`shell.update.error.${result.reason}`) };
    default:
      return null;
  }
});
</script>

<template>
  <div class="flex w-full flex-col gap-2">
    <UButton
      v-if="!collapsed && update.available.value"
      data-test="update-available"
      :label="t('shell.update.availableBadge', { version: update.available.value.version })"
      icon="i-lucide-circle-arrow-up"
      color="primary"
      variant="soft"
      size="sm"
      block
      @click="onOpenRelease"
    />

    <div class="flex items-center gap-2" :class="collapsed ? 'justify-center' : 'justify-between'">
      <UBadge
        v-if="!collapsed && update.version.value"
        data-test="app-version"
        :label="`v${update.version.value}`"
        :title="t('shell.version')"
        color="neutral"
        variant="subtle"
        size="sm"
        class="font-mono"
      />

      <UPopover
        :open="popoverOpen"
        :content="{ side: 'right', align: 'end', sideOffset: 8 }"
        @update:open="onPopoverOpen"
      >
        <UTooltip :text="checkLabel" :content="{ side: 'right' }">
          <div class="relative">
            <UButton
              data-test="update-check"
              :aria-label="checkLabel"
              icon="i-lucide-circle-fading-arrow-up"
              color="neutral"
              variant="ghost"
              size="sm"
              :loading="update.checking.value"
            />
            <span
              v-if="collapsed && update.available.value"
              data-test="update-dot"
              class="pointer-events-none absolute right-1 top-1 size-2 rounded-full bg-primary"
            />
          </div>
        </UTooltip>

        <template #content>
          <div class="w-80 space-y-3 p-3 text-sm">
            <div class="flex items-center justify-between gap-2">
              <p class="font-medium">{{ t('shell.update.title') }}</p>
              <span v-if="update.version.value" class="font-mono text-xs text-muted">
                v{{ update.version.value }}
              </span>
            </div>

            <p
              v-if="status"
              role="status"
              :class="{
                'text-muted': status.tone === 'muted',
                'text-primary': status.tone === 'primary',
                'text-error': status.tone === 'error',
              }"
            >
              {{ status.text }}
            </p>

            <div class="flex flex-wrap gap-2">
              <UButton
                v-if="update.available.value"
                :label="t('shell.update.open')"
                icon="i-lucide-external-link"
                size="xs"
                @click="onOpenRelease"
              />
              <UButton
                :label="t('shell.update.checkAgain')"
                icon="i-lucide-circle-fading-arrow-up"
                color="neutral"
                variant="outline"
                size="xs"
                :loading="update.checking.value"
                @click="update.checkNow()"
              />
            </div>

            <USwitch
              :model-value="update.auto.value"
              :label="t('shell.update.auto')"
              :description="t('shell.update.autoHint')"
              size="sm"
              class="border-t border-default pt-3"
              @update:model-value="(value: boolean) => update.setAuto(value)"
            />
          </div>
        </template>
      </UPopover>
    </div>
  </div>
</template>
