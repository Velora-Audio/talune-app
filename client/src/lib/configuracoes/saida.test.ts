import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { QueueStatus } from '../ipc/types';

const comandos = vi.hoisted(() => ({
  devicesList: vi.fn(),
  deviceSelect: vi.fn(),
  exclusiveSet: vi.fn(),
  queueStatus: vi.fn(),
  onQueueStatus: vi.fn(),
}));

vi.mock('../ipc/commands', () => comandos);

type Saida = typeof import('./saida.svelte').saidaAudio;

let saida: Saida;

const status: QueueStatus = {
  trackId: '1',
  positionMs: 0,
  durationMs: 1000,
  isPlaying: false,
  volume: 1,
  volumeForced: false,
  muted: false,
  qualityRequested: 'LOSSLESS',
  volumeLocked: false,
  volumeLockReason: null,
  repeat: 'Off',
  qualityLabel: null,
  qualityTier: null,
  mode: 'shared',
  deviceId: 'alto-falantes',
  fallback: null,
  source: null,
  error: null,
  buffering: null,
};

beforeEach(async () => {
  for (const comando of Object.values(comandos)) comando.mockReset();
  vi.resetModules();
  ({ saidaAudio: saida } = await import('./saida.svelte'));
});

describe('saidaAudio', () => {
  it('carrega dispositivos sem adotar id: nulo segue no padrão do sistema', async () => {
    comandos.devicesList.mockResolvedValue([
      { id: 'fones', name: 'Fones', isDefault: false },
      { id: 'alto-falantes', name: 'Alto-falantes', isDefault: true },
    ]);

    await saida.carregarDispositivos();

    expect(comandos.devicesList).toHaveBeenCalledTimes(1);
    expect(saida.dispositivos).toHaveLength(2);
    expect(saida.selecionado).toBeNull();
    expect(saida.seguirPadrao).toBe(true);
    expect(saida.carregando).toBe(false);

    saida.selecionado = 'fones';
    await saida.carregarDispositivos();
    expect(saida.selecionado).toBe('fones');
  });

  it('erro de devices.list vira alerta e encerra o carregamento', async () => {
    comandos.devicesList.mockRejectedValue({ message: 'engine offline' });

    await saida.carregarDispositivos();

    expect(saida.erro).toBe('engine offline');
    expect(saida.carregando).toBe(false);
    expect(saida.dispositivos).toBeNull();
  });

  it('aplica modo, dispositivo, trava de volume e fallback do status', () => {
    saida.seguirPadrao = false;
    saida.aplicar({
      ...status,
      mode: 'exclusive',
      deviceId: 'fones',
      volumeLocked: true,
      volumeLockReason: 'exclusive',
      fallback: { requestedMode: 'exclusive', mode: 'shared', code: 'device_busy' },
    });

    expect(saida.modo).toBe('exclusive');
    expect(saida.exclusivo).toBe(true);
    expect(saida.selecionado).toBe('fones');
    expect(saida.volumeTravado).toBe(true);
    expect(saida.volumeLockReason).toBe('exclusive');
    expect(saida.fallback?.code).toBe('device_busy');
  });

  it('modo desconhecido deixa o interruptor sem verdade', () => {
    saida.aplicar({ ...status, mode: null });

    expect(saida.exclusivo).toBeNull();
  });

  it('selecionar envia a intenção e adota o status devolvido', async () => {
    comandos.deviceSelect.mockResolvedValue({ ...status, deviceId: 'fones' });

    await saida.selecionar('fones');

    expect(comandos.deviceSelect).toHaveBeenCalledWith('fones');
    expect(saida.selecionado).toBe('fones');
  });

  it('selecionar nulo envia o padrão do sistema e ignora o id resolvido', async () => {
    comandos.deviceSelect.mockResolvedValue({ ...status, deviceId: 'alto-falantes' });

    await saida.selecionar(null);

    expect(comandos.deviceSelect).toHaveBeenCalledWith(null);
    expect(saida.seguirPadrao).toBe(true);
    expect(saida.selecionado).toBeNull();
  });

  it('recusa da seleção não inventa dispositivo', async () => {
    saida.selecionado = 'alto-falantes';
    comandos.deviceSelect.mockRejectedValue({ message: 'device_not_found' });

    await saida.selecionar('fones');

    expect(saida.selecionado).toBe('alto-falantes');
    expect(saida.erro).toBe('device_not_found');
  });

  it('aplicar com padrão ligado mantém o nulo mesmo com id resolvido', () => {
    saida.selecionado = 'fones';
    saida.seguirPadrao = true;
    saida.aplicar({ ...status, deviceId: 'alto-falantes' });

    expect(saida.selecionado).toBeNull();
  });

  it('exclusivo envia enabled e só aceita o eco do core', async () => {
    comandos.exclusiveSet.mockResolvedValue({ ...status, mode: 'exclusive' });

    expect(await saida.definirExclusivo(true)).toBe(true);
    expect(comandos.exclusiveSet).toHaveBeenCalledWith(true);
    expect(saida.exclusivo).toBe(true);

    comandos.exclusiveSet.mockResolvedValue({ ...status, mode: 'shared' });
    expect(await saida.definirExclusivo(true)).toBe(false);
    expect(saida.exclusivo).toBe(false);
  });

  it('erro do exclusivo redefine o interruptor para o último eco', async () => {
    saida.aplicar({ ...status, mode: 'shared' });
    comandos.exclusiveSet.mockRejectedValue({ message: 'device_busy' });

    expect(await saida.definirExclusivo(true)).toBe(false);

    expect(saida.exclusivo).toBe(false);
    expect(saida.erro).toBe('device_busy');
  });

  it('assina queue-status e para no retorno', async () => {
    const parar = vi.fn();
    comandos.onQueueStatus.mockResolvedValue(parar);

    const cancelar = saida.assinar();
    await Promise.resolve();

    const ouvinte = comandos.onQueueStatus.mock.calls[0]?.[0] as (s: QueueStatus) => void;
    ouvinte({ ...status, mode: 'exclusive' });
    expect(saida.exclusivo).toBe(true);

    cancelar();
    expect(parar).toHaveBeenCalledTimes(1);
  });
});
