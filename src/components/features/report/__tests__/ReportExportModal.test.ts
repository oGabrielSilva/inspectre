// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, h } from 'vue';
import { createI18n } from 'vue-i18n';

import ReportExportModal from '@/components/features/report/ReportExportModal.vue';
import { messages } from '@/i18n';

const exportReport = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(async () => null) }));
vi.mock('@/composables/useFeedback', () => ({
  useFeedback: () => ({ success: vi.fn(), error: vi.fn(), warning: vi.fn(), info: vi.fn() }),
}));
vi.mock('@/composables/useReportExport', async () => {
  const { ref } = await import('vue');
  return { useReportExport: () => ({ exporting: ref(false), exportReport }) };
});

// Stubs mínimos dos componentes do Nuxt UI: o modal só renderiza aberto.
const UModal = defineComponent({
  props: { open: Boolean },
  setup(props, { slots }) {
    return () => (props.open ? h('div', [slots.body?.(), slots.footer?.()]) : null);
  },
});
const USwitch = defineComponent({
  props: { modelValue: Boolean },
  emits: ['update:modelValue'],
  setup(props, { emit }) {
    return () =>
      h('input', {
        type: 'checkbox',
        'data-test': 'identifiers',
        checked: props.modelValue,
        onChange: (e: Event) => emit('update:modelValue', (e.target as HTMLInputElement).checked),
      });
  },
});
const UButton = defineComponent({
  props: { label: String },
  emits: ['click'],
  setup(props, { emit }) {
    return () => h('button', { onClick: () => emit('click') }, props.label);
  },
});

function mountModal() {
  const i18n = createI18n({ legacy: false, locale: 'pt-BR', messages });
  const wrapper = mount(ReportExportModal, {
    props: {
      open: true,
      'onUpdate:open': (value: boolean) => wrapper.setProps({ open: value }),
    },
    global: {
      plugins: [i18n],
      stubs: { UModal, USwitch, UButton, URadioGroup: true },
    },
  });
  return wrapper;
}

const identifiers = (w: ReturnType<typeof mountModal>) =>
  w.find<HTMLInputElement>('[data-test="identifiers"]');
const button = (w: ReturnType<typeof mountModal>, label: string) =>
  w.findAll('button').find((b) => b.text() === label)!;

async function reopen(wrapper: ReturnType<typeof mountModal>) {
  await wrapper.setProps({ open: false });
  await wrapper.setProps({ open: true });
}

describe('ReportExportModal', () => {
  beforeEach(() => {
    exportReport.mockReset();
    exportReport.mockResolvedValue({ path: null, errors: [] });
  });

  it('começa com seriais ocultos', () => {
    expect(identifiers(mountModal()).element.checked).toBe(false);
  });

  it('desliga a chave de seriais ao cancelar o modal', async () => {
    const wrapper = mountModal();
    await identifiers(wrapper).setValue(true);
    await button(wrapper, 'Cancelar').trigger('click');
    expect(wrapper.props('open')).toBe(false);

    await wrapper.setProps({ open: true });
    expect(identifiers(wrapper).element.checked).toBe(false);
  });

  it('desliga a chave quando o modal fecha por fora (Esc, X, clique fora)', async () => {
    const wrapper = mountModal();
    await identifiers(wrapper).setValue(true);
    await reopen(wrapper);
    expect(identifiers(wrapper).element.checked).toBe(false);
  });

  it('exportação depois de cancelar o diálogo de salvar não leva seriais', async () => {
    const wrapper = mountModal();
    await identifiers(wrapper).setValue(true);
    await button(wrapper, 'Salvar relatório').trigger('click');
    await flushPromises();
    expect(exportReport).toHaveBeenLastCalledWith(
      expect.objectContaining({ includeIdentifiers: true }),
    );

    // Usuário cancelou o diálogo de salvar, fechou o modal e voltou depois.
    await reopen(wrapper);
    await button(wrapper, 'Salvar relatório').trigger('click');
    await flushPromises();
    expect(exportReport).toHaveBeenLastCalledWith(
      expect.objectContaining({ includeIdentifiers: false }),
    );
  });
});
