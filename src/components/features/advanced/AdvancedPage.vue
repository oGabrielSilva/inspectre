<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import AdvancedCommand from '@/components/features/advanced/AdvancedCommand.vue';
import AdvancedCpuCard from '@/components/features/advanced/AdvancedCpuCard.vue';
import AdvancedMemoryCard from '@/components/features/advanced/AdvancedMemoryCard.vue';
import AdvancedSpdCard from '@/components/features/advanced/AdvancedSpdCard.vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppCard from '@/components/ui/AppCard.vue';
import AppDataRow from '@/components/ui/AppDataRow.vue';
import { useAdvancedMode } from '@/composables/useAdvancedMode';
import { PAWNIO_INSTALL_COMMAND, PAWNIO_UNINSTALL_COMMAND } from '@/shared/pawnio';

const { t } = useI18n();
const { status, snapshot, loading, error, refresh, setEnabled, openOfficialSite } =
  useAdvancedMode();

const confirmOpen = ref(false);

onMounted(() => refresh());

const enabled = computed(() => status.value?.enabled ?? false);
const availability = computed(() => status.value?.availability ?? null);
const installed = computed(() => availability.value === 'installed');
const canToggle = computed(() => availability.value !== 'unsupported_platform');

function onToggle(value: boolean) {
  if (value) {
    confirmOpen.value = true;
  } else {
    setEnabled(false);
  }
}

async function onConfirm() {
  confirmOpen.value = false;
  await setEnabled(true);
}
</script>

<template>
  <div class="space-y-4 p-4">
    <header class="flex items-center justify-between gap-2">
      <h1 class="text-base font-semibold">{{ t('advanced.title') }}</h1>
      <AppButton
        v-if="enabled && installed"
        :label="t('advanced.actions.refresh')"
        icon="i-lucide-refresh-cw"
        variant="ghost"
        size="sm"
        :loading="loading"
        @click="refresh()"
      />
    </header>

    <p class="text-muted max-w-3xl text-sm">{{ t('advanced.intro') }}</p>

    <UAlert
      v-if="error"
      color="error"
      icon="i-lucide-circle-alert"
      :title="t(`errors.${error.code}.title`)"
      :description="t(`errors.${error.code}.description`)"
    />

    <div class="grid gap-4 lg:grid-cols-2">
      <AppCard :title="t('advanced.status.title')">
        <div class="space-y-3">
          <USwitch
            :model-value="enabled"
            :disabled="!canToggle || loading"
            :label="t('advanced.toggle.label')"
            :description="enabled ? t('advanced.toggle.on') : t('advanced.toggle.off')"
            @update:model-value="onToggle"
          />
          <div v-if="availability" class="space-y-1">
            <AppDataRow
              :label="t('advanced.status.title')"
              :value="t(`advanced.status.${availability}`)"
            />
            <AppDataRow :label="t('advanced.status.version')" :value="status?.driverVersion" />
            <AppDataRow :label="t('advanced.status.location')" :value="status?.installLocation" />
          </div>
        </div>
      </AppCard>

      <AppCard :title="t('advanced.risks.title')">
        <ul class="text-muted list-disc space-y-2 ps-4 text-sm">
          <li>{{ t('advanced.risks.admin') }}</li>
          <li>{{ t('advanced.risks.anticheat') }}</li>
          <li>{{ t('advanced.risks.hvci') }}</li>
        </ul>
      </AppCard>

      <AppCard
        v-if="availability === 'not_installed' || availability === 'broken'"
        :title="t('advanced.install.title')"
        class="lg:col-span-2"
      >
        <div class="space-y-3 text-sm">
          <p>{{ t('advanced.install.steps') }}</p>
          <AdvancedCommand :command="PAWNIO_INSTALL_COMMAND" />
          <p class="text-muted">{{ t('advanced.install.after') }}</p>
          <AppButton
            :label="t('advanced.install.open')"
            icon="i-lucide-external-link"
            color="neutral"
            variant="link"
            size="sm"
            @click="openOfficialSite()"
          />
          <p class="text-muted">{{ t('advanced.install.remove') }}</p>
          <AdvancedCommand :command="PAWNIO_UNINSTALL_COMMAND" />
        </div>
      </AppCard>

      <template v-if="snapshot">
        <AdvancedCpuCard :cpu="snapshot.cpu" />
        <AdvancedMemoryCard :memory="snapshot.memory" />
        <AdvancedSpdCard :spd="snapshot.spd" class="lg:col-span-2" />
      </template>
    </div>

    <UModal
      v-model:open="confirmOpen"
      :title="t('advanced.confirm.title')"
      :description="t('advanced.confirm.description')"
    >
      <template #footer>
        <div class="flex w-full justify-end gap-2">
          <AppButton
            :label="t('advanced.confirm.cancel')"
            color="neutral"
            variant="ghost"
            @click="confirmOpen = false"
          />
          <AppButton :label="t('advanced.confirm.confirm')" color="warning" @click="onConfirm" />
        </div>
      </template>
    </UModal>
  </div>
</template>
