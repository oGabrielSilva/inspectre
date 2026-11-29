// @vitest-environment happy-dom
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';
import { defineComponent, h, type PropType } from 'vue';
import { createI18n } from 'vue-i18n';

import AboutDialog from '@/components/features/about/AboutDialog.vue';
import shell from '@/i18n/locales/pt-BR/shell.json';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(async () => 'Copyright (c) Martin Mares and Albert Pool'),
}));

type ModalUi = Partial<Record<'content' | 'body' | 'header', string>>;

// Stub do UModal do Nuxt UI: guarda o `ui` recebido e renderiza o corpo aberto.
let receivedUi: ModalUi = {};
const UModal = defineComponent({
  props: { ui: { type: Object as PropType<ModalUi>, default: () => ({}) } },
  emits: ['update:open'],
  setup(props, { slots, emit }) {
    receivedUi = props.ui;
    return () =>
      h('div', [
        h('button', { 'data-test': 'trigger', onClick: () => emit('update:open', true) }),
        slots.body?.(),
      ]);
  },
});

function mountDialog() {
  const i18n = createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': { shell } } });
  return mount(AboutDialog, {
    global: { plugins: [i18n], stubs: { UModal, UButton: true, USkeleton: true } },
  });
}

describe('AboutDialog', () => {
  it('o app é um contexto de empilhamento isolado, então o modal no body cobre a janela toda', () => {
    // Os modais do Nuxt UI vão para o <body>. Sem `isolate` no #app, a barra
    // lateral (fixed, z-10) fica por cima do overlay e do próprio modal.
    const html = readFileSync(resolve(process.cwd(), 'index.html'), 'utf8');
    expect(html).toMatch(/<div id="app" class="isolate"><\/div>/);
  });

  it('tem uma só área rolável: o corpo do modal, não a caixa do texto', async () => {
    const wrapper = mountDialog();
    await wrapper.find('[data-test="trigger"]').trigger('click');
    await flushPromises();

    expect(receivedUi.body).toContain('overflow-y-auto');
    const text = wrapper.find('pre');
    expect(text.text()).toContain('Martin Mares');
    expect(text.classes()).toContain('whitespace-pre-wrap');
    expect(text.classes().some((c) => c.startsWith('overflow') || c.startsWith('max-h'))).toBe(
      false,
    );
  });
});
