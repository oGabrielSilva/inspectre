import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

describe('useThirdPartyNotices', () => {
  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
  });

  it('busca os avisos uma vez e reaproveita', async () => {
    invoke.mockResolvedValue('Copyright (c) Martin Mares and Albert Pool');
    const { useThirdPartyNotices } = await import('@/composables/useThirdPartyNotices');
    const notices = useThirdPartyNotices();

    await notices.load();
    await notices.load();

    expect(invoke).toHaveBeenCalledOnce();
    expect(invoke).toHaveBeenCalledWith('third_party_notices');
    expect(notices.text.value).toContain('Martin Mares');
    expect(notices.failed.value).toBe(false);
  });

  it('marca a falha sem lançar', async () => {
    invoke.mockRejectedValue(new Error('ipc'));
    const { useThirdPartyNotices } = await import('@/composables/useThirdPartyNotices');
    const notices = useThirdPartyNotices();

    await notices.load();

    expect(notices.text.value).toBeNull();
    expect(notices.failed.value).toBe(true);
  });
});
