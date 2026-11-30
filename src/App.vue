<script setup lang="ts">
import type { NavigationMenuItem } from '@nuxt/ui';
import { invoke } from '@tauri-apps/api/core';
import { computed, defineAsyncComponent, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import AboutDialog from '@/components/features/about/AboutDialog.vue';
import ReportExportModal from '@/components/features/report/ReportExportModal.vue';
import SectionPlaceholder from '@/components/features/SectionPlaceholder.vue';
import SidebarUpdate from '@/components/features/update/SidebarUpdate.vue';
import { useAppLocale } from '@/composables/useAppLocale';
import { useFeedback } from '@/composables/useFeedback';
import { logger } from '@/utils/logger';

// Cada aba vira um chunk próprio; a aba Lab só é carregada em dev.
const CpuPage = defineAsyncComponent(() => import('@/components/features/cpu/CpuPage.vue'));
const MainboardPage = defineAsyncComponent(
  () => import('@/components/features/mainboard/MainboardPage.vue'),
);
const MemoryPage = defineAsyncComponent(
  () => import('@/components/features/memory/MemoryPage.vue'),
);
const GraphicsPage = defineAsyncComponent(
  () => import('@/components/features/graphics/GraphicsPage.vue'),
);
const BenchPage = defineAsyncComponent(() => import('@/components/features/bench/BenchPage.vue'));
const AdvancedPage = defineAsyncComponent(
  () => import('@/components/features/advanced/AdvancedPage.vue'),
);
const LabIconsPage = defineAsyncComponent(
  () => import('@/components/features/lab/LabIconsPage.vue'),
);
const ShareDialog = defineAsyncComponent(
  () => import('@/components/features/share/ShareDialog.vue'),
);

type Section = 'cpu' | 'mainboard' | 'memory' | 'graphics' | 'bench' | 'advanced' | 'lab';

const isDev = import.meta.env.DEV;

const { t } = useI18n();
const feedback = useFeedback();
const appLocale = useAppLocale();

const exportOpen = ref(false);

const localeItems = computed(() =>
  appLocale.options.map((option) => ({
    label: option.label,
    type: 'checkbox' as const,
    checked: appLocale.locale.value === option.value,
    onSelect: () => appLocale.setLocale(option.value),
  })),
);

const open = ref(true);
const active = ref<Section>('cpu');
const filter = ref('');
const capturing = ref(false);
// O painel só é montado (e os probes só rodam) depois do primeiro clique.
const shareOpen = ref(false);
const shareMounted = ref(false);

function onShare() {
  shareMounted.value = true;
  shareOpen.value = true;
}

async function onCapture() {
  if (capturing.value) return;
  capturing.value = true;
  try {
    const saved = await invoke<string | null>('capture_window', { section: active.value });
    if (!saved) return;

    feedback.success({
      title: t('shell.capture.success.title'),
      description: t('shell.capture.success.description', { path: saved }),
      actions: [
        {
          icon: 'i-lucide-image',
          label: t('shell.capture.open'),
          onClick: () => {
            invoke('open_last_capture').catch((err) => logger.error('falha ao abrir arquivo', err));
          },
        },
      ],
    });
  } catch (error: unknown) {
    const code = (error as { code?: string })?.code ?? 'capture';
    feedback.error({ code });
    logger.error('falha ao capturar tela', error);
  } finally {
    capturing.value = false;
  }
}

const sections = computed(() => {
  const base = [
    { id: 'cpu' as Section, label: t('shell.sections.cpu'), icon: 'i-lucide-cpu' },
    {
      id: 'mainboard' as Section,
      label: t('shell.sections.mainboard'),
      icon: 'i-lucide-circuit-board',
    },
    { id: 'memory' as Section, label: t('shell.sections.memory'), icon: 'i-lucide-memory-stick' },
    { id: 'graphics' as Section, label: t('shell.sections.graphics'), icon: 'i-lucide-monitor' },
    { id: 'bench' as Section, label: t('shell.sections.bench'), icon: 'i-lucide-gauge' },
    {
      id: 'advanced' as Section,
      label: t('shell.sections.advanced'),
      icon: 'i-lucide-shield-half',
    },
  ];
  if (isDev) {
    base.push({
      id: 'lab' as Section,
      label: t('shell.sections.lab'),
      icon: 'i-lucide-flask-conical',
    });
  }
  return base;
});

const sectionComponent = computed(() => {
  switch (active.value) {
    case 'cpu':
      return CpuPage;
    case 'mainboard':
      return MainboardPage;
    case 'memory':
      return MemoryPage;
    case 'graphics':
      return GraphicsPage;
    case 'bench':
      return BenchPage;
    case 'advanced':
      return AdvancedPage;
    case 'lab':
      return LabIconsPage;
    default:
      return SectionPlaceholder;
  }
});

const navItems = computed<NavigationMenuItem[]>(() => {
  const query = filter.value.trim().toLowerCase();
  return sections.value
    .filter((section) => !query || section.label.toLowerCase().includes(query))
    .map((section) => ({
      label: section.label,
      icon: section.icon,
      active: active.value === section.id,
      onSelect: () => {
        active.value = section.id;
      },
    }));
});
</script>

<template>
  <UApp :locale="appLocale.uiLocale.value">
    <div class="flex h-screen bg-neutral-50 dark:bg-neutral-950">
      <USidebar
        v-model:open="open"
        variant="inset"
        collapsible="icon"
        :ui="{ container: 'h-full' }"
      >
        <template #header>
          <div class="flex items-center gap-2 min-w-0">
            <div
              class="flex size-8 shrink-0 items-center justify-center rounded-md bg-primary text-inverted"
            >
              <UIcon name="i-lucide-microscope" class="size-5" />
            </div>
            <span v-if="open" class="truncate text-base font-semibold">Inspectre</span>
          </div>
        </template>

        <UInput
          v-model="filter"
          icon="i-lucide-search"
          :placeholder="t('shell.search.placeholder')"
          size="sm"
        />

        <UNavigationMenu :items="navItems" orientation="vertical" tooltip />

        <template #footer>
          <SidebarUpdate :collapsed="!open" />
        </template>
      </USidebar>

      <div
        class="flex-1 flex flex-col overflow-hidden lg:peer-data-[variant=inset]:not-peer-data-[collapsible=offcanvas]:ms-0 peer-data-[variant=inset]:m-4 peer-data-[variant=inset]:rounded-xl peer-data-[variant=inset]:shadow-sm peer-data-[variant=inset]:ring peer-data-[variant=inset]:ring-default bg-default"
      >
        <header
          class="h-(--ui-header-height) shrink-0 flex items-center gap-2 px-4 border-b border-default"
        >
          <UButton
            icon="i-lucide-panel-left"
            color="neutral"
            variant="ghost"
            :aria-label="t('shell.toggleSidebar')"
            @click="open = !open"
          />
          <span class="font-medium">{{ t(`shell.sections.${active}`) }}</span>
          <div class="flex-1" />
          <UDropdownMenu :items="localeItems">
            <UButton
              icon="i-lucide-languages"
              color="neutral"
              variant="link"
              :aria-label="t('shell.language')"
            />
          </UDropdownMenu>
          <UButton
            icon="i-lucide-file-down"
            color="neutral"
            variant="link"
            :aria-label="t('report.export.trigger')"
            @click="exportOpen = true"
          />
          <UButton
            icon="i-lucide-share-2"
            color="neutral"
            variant="link"
            :aria-label="t('share.trigger')"
            @click="onShare"
          />
          <UButton
            icon="i-lucide-camera"
            color="neutral"
            variant="link"
            :aria-label="t('shell.capture.trigger')"
            @click="onCapture"
          />
          <AboutDialog />
        </header>

        <main class="flex-1 overflow-auto">
          <component :is="sectionComponent" />
        </main>
        <ReportExportModal v-model:open="exportOpen" />
      </div>
    </div>

    <ShareDialog v-if="shareMounted" v-model:open="shareOpen" />
  </UApp>
</template>
