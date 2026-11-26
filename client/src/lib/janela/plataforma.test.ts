import { describe, expect, it, vi } from 'vitest';
import { Plataforma } from './plataforma.svelte';
import { clientInfo } from '../ipc/commands';

vi.mock('../ipc/commands', () => ({ clientInfo: vi.fn() }));

const SISTEMAS = [
  ['macos', 'macos'],
  ['windows', 'windows'],
  ['linux', 'linux'],
] as const;

describe('plataforma', () => {
  it('começa em outro, sem carga concluída', () => {
    const alvo = new Plataforma();

    expect(alvo.sistema).toBe('outro');
    expect(alvo.carregada).toBe(false);
  });

  it('reconhece macOS, Windows e Linux', () => {
    const alvo = new Plataforma();

    for (const [entrada, esperado] of SISTEMAS) {
      alvo.definir(entrada);
      expect(alvo.sistema).toBe(esperado);
      expect(alvo.carregada).toBe(true);
    }
  });

  it('cai em outro quando o sistema não é um dos três', () => {
    const alvo = new Plataforma();

    alvo.definir('android');
    expect(alvo.sistema).toBe('outro');
    expect(alvo.carregada).toBe(true);
  });

  it('só se diz dentro do Tauri quando o IPC responde', async () => {
    vi.mocked(clientInfo).mockResolvedValueOnce({ version: '0.0.0', plataforma: 'windows', material: null, trace: false });
    const alvo = new Plataforma();

    await alvo.carregar();

    expect(alvo.sistema).toBe('windows');
    expect(alvo.emTauri).toBe(true);
  });

  it('guarda o material nativo que o shell confirma', async () => {
    vi.mocked(clientInfo).mockResolvedValueOnce({ version: '0.0.0', plataforma: 'windows', material: 'mica', trace: false });
    const alvo = new Plataforma();

    await alvo.carregar();

    expect(alvo.material).toBe('mica');
    expect(alvo.emTauri).toBe(true);
  });

  it('sem material confirmado fica nulo', async () => {
    vi.mocked(clientInfo).mockResolvedValueOnce({ version: '0.0.0', plataforma: 'macos', material: null, trace: false });
    const alvo = new Plataforma();

    await alvo.carregar();

    expect(alvo.material).toBeNull();
  });

  it('no navegador fica em outro e fora do Tauri', async () => {
    vi.mocked(clientInfo).mockRejectedValueOnce(new Error('IPC indisponível'));
    const alvo = new Plataforma();

    await alvo.carregar();

    expect(alvo.sistema).toBe('outro');
    expect(alvo.carregada).toBe(true);
    expect(alvo.emTauri).toBe(false);
  });
});
