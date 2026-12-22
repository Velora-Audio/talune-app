import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  accentDoSistema,
  PreferenciaLocal,
  seloDeQualidade,
} from './preferenciaLocal.svelte';

function armazemFalso(inicial: Record<string, string> = {}) {
  const itens = new Map(Object.entries(inicial));
  vi.stubGlobal('localStorage', {
    getItem: (chave: string) => itens.get(chave) ?? null,
    setItem: (chave: string, valor: string) => {
      itens.set(chave, valor);
    },
  });
  return itens;
}

afterEach(() => {
  vi.unstubAllGlobals();
  accentDoSistema.definir(true);
  seloDeQualidade.definir(true);
});

describe('preferência local', () => {
  it('sem valor gravado usa o padrão', () => {
    armazemFalso();

    expect(new PreferenciaLocal('talune.teste', true).ligado).toBe(true);
    expect(new PreferenciaLocal('talune.teste', false).ligado).toBe(false);
  });

  it('lê o valor gravado no armazém', () => {
    armazemFalso({ 'talune.teste': 'desligado' });

    expect(new PreferenciaLocal('talune.teste', true).ligado).toBe(false);
  });

  it('grava a escolha e a devolve na leitura seguinte', () => {
    const itens = armazemFalso();
    const preferencia = new PreferenciaLocal('talune.teste', true);

    preferencia.definir(false);

    expect(preferencia.ligado).toBe(false);
    expect(itens.get('talune.teste')).toBe('desligado');
    expect(new PreferenciaLocal('talune.teste', true).ligado).toBe(false);

    preferencia.definir(true);

    expect(itens.get('talune.teste')).toBe('ligado');
  });

  it('sem armazém continua funcionando em memória', () => {
    vi.stubGlobal('localStorage', undefined);
    const preferencia = new PreferenciaLocal('talune.teste', true);

    preferencia.definir(false);

    expect(preferencia.ligado).toBe(false);
  });

  it('armazém que falha na escrita não derruba a escolha', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => null,
      setItem: () => {
        throw new Error('cota');
      },
    });
    const preferencia = new PreferenciaLocal('talune.teste', true);

    expect(() => preferencia.definir(false)).not.toThrow();
    expect(preferencia.ligado).toBe(false);
  });

  it('accent do sistema e selo de qualidade nascem ligados com chaves próprias', () => {
    expect(accentDoSistema.ligado).toBe(true);
    expect(seloDeQualidade.ligado).toBe(true);
    expect(accentDoSistema.chave).toBe('talune.accent-do-sistema');
    expect(seloDeQualidade.chave).toBe('talune.selo-qualidade');
  });
});
