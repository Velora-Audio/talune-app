import { afterEach, describe, expect, it, vi } from 'vitest';
import { sessaoAuth } from '../ipc/sessaoAuth.svelte';
import {
  BuscasRecentes,
  chaveBuscasRecentes,
  MAXIMO_BUSCAS_RECENTES,
} from './buscasRecentes.svelte';

function armazemFalso(inicial: Record<string, string> = {}): Map<string, string> {
  const itens = new Map(Object.entries(inicial));
  vi.stubGlobal('localStorage', {
    getItem: (chave: string) => itens.get(chave) ?? null,
    setItem: (chave: string, valor: string) => {
      itens.set(chave, valor);
    },
    removeItem: (chave: string) => {
      itens.delete(chave);
    },
  });
  return itens;
}

afterEach(() => {
  vi.unstubAllGlobals();
  sessaoAuth.encerrar();
});

describe('chave das buscas recentes', () => {
  it('separa a chave por conta e cai em anonima sem sessão', () => {
    expect(chaveBuscasRecentes('Íris')).toBe('talune.buscas-recentes:Íris');
    expect(chaveBuscasRecentes(null)).toBe('talune.buscas-recentes:anonima');
    expect(chaveBuscasRecentes('  ')).toBe('talune.buscas-recentes:anonima');
  });
});

describe('buscas recentes', () => {
  it('guarda no máximo 12 termos, os mais novos primeiro', () => {
    armazemFalso();
    const recentes = new BuscasRecentes();

    for (let indice = 1; indice <= 13; indice += 1) {
      recentes.registrar(`termo ${indice}`);
    }

    expect(recentes.termos).toHaveLength(MAXIMO_BUSCAS_RECENTES);
    expect(recentes.termos[0]).toBe('termo 13');
    expect(recentes.termos).not.toContain('termo 1');
  });

  it('não duplica o termo: repetir move para o topo', () => {
    armazemFalso();
    const recentes = new BuscasRecentes();

    recentes.registrar('rock');
    recentes.registrar('pop');
    recentes.registrar('rock');

    expect(recentes.termos).toEqual(['rock', 'pop']);
  });

  it('ignora termo vazio', () => {
    armazemFalso();
    const recentes = new BuscasRecentes();

    recentes.registrar('   ');

    expect(recentes.termos).toEqual([]);
  });

  it('persiste por conta e não vaza entre contas', () => {
    const itens = armazemFalso();
    const recentes = new BuscasRecentes();

    sessaoAuth.nome = 'Conta A';
    recentes.registrar('samba');

    sessaoAuth.nome = 'Conta B';
    recentes.sincronizar();

    expect(recentes.termos).toEqual([]);

    recentes.registrar('jazz');

    sessaoAuth.nome = 'Conta A';
    recentes.sincronizar();

    expect(recentes.termos).toEqual(['samba']);
    expect(itens.get('talune.buscas-recentes:Conta A')).toBe('["samba"]');
    expect(itens.get('talune.buscas-recentes:Conta B')).toBe('["jazz"]');
  });

  it('recarrega os termos gravados numa nova instância', () => {
    armazemFalso({ 'talune.buscas-recentes:anonima': '["rock","pop"]' });

    const recentes = new BuscasRecentes();
    recentes.sincronizar();

    expect(recentes.termos).toEqual(['rock', 'pop']);
  });

  it('ignora gravação inválida', () => {
    armazemFalso({ 'talune.buscas-recentes:anonima': 'não-json' });

    const recentes = new BuscasRecentes();
    recentes.sincronizar();

    expect(recentes.termos).toEqual([]);
  });
});
