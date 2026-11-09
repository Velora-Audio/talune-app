import { describe, expect, it } from 'vitest';
import { secoesVisiveis } from './navegacao';

describe('secoesVisiveis', () => {
  it('mostra principal e colecao quando logada', () => {
    const secoes = secoesVisiveis(true);

    expect(secoes.principal.length).toBeGreaterThan(0);
    expect(secoes.colecao.length).toBeGreaterThan(0);
  });

  it('o item da colecao leva para /library como Álbuns', () => {
    expect(secoesVisiveis(true).colecao).toContainEqual({
      rota: '/library',
      rotulo: 'Álbuns',
      icone: 'biblioteca',
    });
    expect(secoesVisiveis(true).colecao.some((item) => item.rotulo === 'Biblioteca')).toBe(false);
  });

  it('esconde a colecao quando deslogada', () => {
    expect(secoesVisiveis(false).colecao).toEqual([]);
  });

  it('mantem o principal identico nos dois estados', () => {
    expect(secoesVisiveis(false).principal).toEqual(secoesVisiveis(true).principal);
  });

  it('oferece entrar so quando deslogada', () => {
    const rotas = (logada: boolean) => secoesVisiveis(logada).rodape.map((d) => d.rota);

    expect(rotas(false)).toContain('/auth');
    expect(rotas(true)).not.toContain('/auth');
  });

  it('mantem ajustes nos dois estados', () => {
    expect(secoesVisiveis(true).rodape.map((d) => d.rota)).toContain('/settings');
    expect(secoesVisiveis(false).rodape.map((d) => d.rota)).toContain('/settings');
  });
});
