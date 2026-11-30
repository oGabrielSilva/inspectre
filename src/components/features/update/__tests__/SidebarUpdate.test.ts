// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, h } from 'vue';
import { createI18n } from 'vue-i18n';

import SidebarUpdate from '@/components/features/update/SidebarUpdate.vue';
import shell from '@/i18n/locales/pt-BR/shell.json';

const invoke = vi.fn();
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock('@tauri-apps/api/app', () => ({ getVersion: async () => '0.3.1' }));
vi.mock('@/composables/useFeedback', () => ({ useFeedback: () => ({ error: vi.fn() }) }));

// Stubs simples do Nuxt UI: renderizam rótulo e conteúdo para o texto aparecer.
const UBadge = defineComponent({
  props: { label: String },
  setup:
    (props, { slots, attrs }) =>
    () =>
      h('span', attrs, [props.label, slots.default?.()]),
});
const UButton = defineComponent({
  props: { label: String },
  emits: ['click'],
  setup:
    (props, { emit, attrs }) =>
    () =>
      h('button', { ...attrs, onClick: () => emit('click') }, props.label),
});
const UPopover = defineComponent({
  setup:
    (_, { slots }) =>
    () =>
      h('div', [slots.default?.(), slots.content?.()]),
});
const UTooltip = defineComponent({
  setup:
    (_, { slots }) =>
    () =>
      h('div', slots.default?.()),
});

function mountUpdate(collapsed = false) {
  const i18n = createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': { shell } } });
  return mount(SidebarUpdate, {
    props: { collapsed },
    global: { plugins: [i18n], stubs: { UBadge, UButton, UPopover, UTooltip, USwitch: true } },
  });
}

describe('SidebarUpdate', () => {
  beforeEach(() => {
    localStorage.clear();
    invoke.mockReset();
  });

  it('mostra a versão lida em runtime e o botão de buscar atualização', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{"tag_name":"v0.3.1"}')));
    const wrapper = mountUpdate();
    await flushPromises();

    expect(wrapper.get('[data-test="app-version"]').text()).toBe('v0.3.1');
    expect(wrapper.get('[data-test="update-check"]').attributes('aria-label')).toBe(
      'Buscar atualização',
    );
    expect(wrapper.find('[data-test="update-available"]').exists()).toBe(false);
  });

  it('com versão nova, mostra o aviso no menu lateral sem modal', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{"tag_name":"v0.4.0"}')));
    const wrapper = mountUpdate();
    await flushPromises();

    expect(wrapper.get('[data-test="update-available"]').text()).toContain('Nova versão 0.4.0');
  });

  it('com o menu recolhido, mostra só o ícone, sem texto de versão', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{"tag_name":"v0.4.0"}')));
    const wrapper = mountUpdate(true);
    await flushPromises();

    expect(wrapper.find('[data-test="app-version"]').exists()).toBe(false);
    expect(wrapper.find('[data-test="update-available"]').exists()).toBe(false);
    expect(wrapper.get('[data-test="update-check"]').attributes('aria-label')).toBe(
      'Nova versão 0.4.0',
    );
    expect(wrapper.find('[data-test="update-dot"]').exists()).toBe(true);
  });

  it('não é mais um rodapé da janela', () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{"tag_name":"v0.3.1"}')));
    const wrapper = mountUpdate();
    expect(wrapper.find('footer').exists()).toBe(false);
  });
});
