import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

const installed = {
  enabled: false,
  availability: 'installed',
  driverVersion: '2.2.0.0',
  installLocation: 'C:\\Program Files\\PawnIO',
  detail: null,
};

describe('useAdvancedMode', () => {
  beforeEach(() => {
    vi.resetModules();
    invoke.mockReset();
  });

  it('consulta só o status e não lê o hardware enquanto estiver desligado', async () => {
    invoke.mockResolvedValue(installed);
    const { useAdvancedMode } = await import('@/composables/useAdvancedMode');
    const mode = useAdvancedMode();

    await mode.refresh();

    expect(invoke).toHaveBeenCalledOnce();
    expect(invoke).toHaveBeenCalledWith('advanced_status', undefined);
    expect(mode.status.value?.availability).toBe('installed');
    expect(mode.snapshot.value).toBeNull();
  });

  it('ao ligar, persiste a escolha e lê o snapshot', async () => {
    const snapshot = { cpu: { packageTemperatureC: 55 }, memory: {}, spd: { slots: [] } };
    invoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'set_advanced_mode') return { ...installed, enabled: true };
      if (cmd === 'advanced_snapshot') return snapshot;
      throw new Error(cmd);
    });
    const { useAdvancedMode } = await import('@/composables/useAdvancedMode');
    const mode = useAdvancedMode();

    await mode.setEnabled(true);

    expect(invoke).toHaveBeenNthCalledWith(1, 'set_advanced_mode', { enabled: true });
    expect(invoke).toHaveBeenNthCalledWith(2, 'advanced_snapshot', undefined);
    expect(mode.snapshot.value).toEqual(snapshot);
  });

  it('ligado mas sem PawnIO instalado não tenta ler', async () => {
    invoke.mockResolvedValue({ ...installed, enabled: true, availability: 'not_installed' });
    const { useAdvancedMode } = await import('@/composables/useAdvancedMode');
    const mode = useAdvancedMode();

    await mode.refresh();

    expect(invoke).toHaveBeenCalledOnce();
    expect(mode.snapshot.value).toBeNull();
  });

  it('erro do backend vira estado de erro sem lançar', async () => {
    invoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'advanced_status') return { ...installed, enabled: true };
      throw { code: 'driver_unavailable', details: { reason: 'x' } };
    });
    const { useAdvancedMode } = await import('@/composables/useAdvancedMode');
    const mode = useAdvancedMode();

    await expect(mode.refresh()).resolves.toBeUndefined();

    expect(mode.error.value?.code).toBe('driver_unavailable');
    expect(mode.loading.value).toBe(false);
  });

  it('ao desligar, descarta o snapshot', async () => {
    invoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'set_advanced_mode') return installed;
      return { cpu: {}, memory: {}, spd: { slots: [] } };
    });
    const { useAdvancedMode } = await import('@/composables/useAdvancedMode');
    const mode = useAdvancedMode();
    mode.snapshot.value = { cpu: {}, memory: {}, spd: { slots: [] } } as never;

    await mode.setEnabled(false);

    expect(mode.snapshot.value).toBeNull();
    expect(invoke).toHaveBeenCalledOnce();
  });
});
