import { describe, expect, it } from 'vitest';
import { routes } from '../router/routes';
import {
  construirMenu,
  rotuloBarraLateral,
  rotuloReproducao,
  ROTAS_MENU,
  type EstadoMenuApp,
  type ItemMenuModelo,
} from './menuApp';

const DESLOGADA: EstadoMenuApp = {
  logada: false,
  tocando: false,
  temFaixa: false,
  recolhida: false,
};

function item(id: string, estado: EstadoMenuApp = DESLOGADA): ItemMenuModelo | undefined {
  return construirMenu(estado)
    .flatMap((secao) => secao.itens)
    .find((candidato) => candidato.id === id);
}

function itens(titulo: string): ItemMenuModelo[] {
  return construirMenu(DESLOGADA).find((secao) => secao.titulo === titulo)?.itens ?? [];
}

describe('menuApp', () => {
  it('tem quatro seções e nenhum About ou Quit', () => {
    const modelo = construirMenu(DESLOGADA);

    expect(modelo.map((secao) => secao.titulo)).toEqual([
      'Sessão',
      'Ir para',
      'Reprodução',
      'Ver',
    ]);

    for (const secao of modelo) {
      for (const entrada of secao.itens) {
        expect(entrada.id).not.toMatch(/about|quit/i);
        expect(entrada.rotulo).not.toMatch(/sobre|about|quit/i);
      }
    }
  });

  it('habilita Entrar deslogada e Sair logada', () => {
    expect(item('entrar')?.desabilitado).toBe(false);
    expect(item('sair')?.desabilitado).toBe(true);

    const logada: EstadoMenuApp = { ...DESLOGADA, logada: true };
    expect(item('entrar', logada)?.desabilitado).toBe(true);
    expect(item('sair', logada)?.desabilitado).toBe(false);
  });

  it('aponta para rotas que existem na tabela do roteador', () => {
    expect(ROTAS_MENU.map((destino) => destino.rota)).toEqual([
      '/',
      '/explore',
      '/feed',
      '/library',
      '/settings',
    ]);

    for (const destino of ROTAS_MENU) {
      expect(routes[destino.rota]).toBeTypeOf('function');
    }

    expect(itens('Ir para')).toHaveLength(ROTAS_MENU.length);
  });

  it('desabilita o transporte sem faixa e alterna o rótulo', () => {
    for (const id of ['transporte-alternar', 'transporte-proxima', 'transporte-anterior']) {
      expect(item(id)?.desabilitado).toBe(true);
    }
    expect(item('transporte-alternar')?.rotulo).toBe('Tocar');

    const pausado: EstadoMenuApp = { ...DESLOGADA, temFaixa: true, tocando: false };
    expect(item('transporte-alternar', pausado)?.desabilitado).toBe(false);
    expect(item('transporte-alternar', pausado)?.rotulo).toBe('Tocar');

    const tocando: EstadoMenuApp = { ...DESLOGADA, temFaixa: true, tocando: true };
    expect(item('transporte-alternar', tocando)?.rotulo).toBe('Pausar');
  });

  it('marca e alterna o rótulo da barra lateral', () => {
    expect(item('barra-lateral')?.rotulo).toBe('Recolher barra lateral');
    expect(item('barra-lateral')?.marcado).toBe(false);

    const recolhida: EstadoMenuApp = { ...DESLOGADA, recolhida: true };
    expect(item('barra-lateral', recolhida)?.rotulo).toBe('Expandir barra lateral');
    expect(item('barra-lateral', recolhida)?.marcado).toBe(true);

    expect(rotuloBarraLateral(false)).toBe('Recolher barra lateral');
    expect(rotuloBarraLateral(true)).toBe('Expandir barra lateral');
    expect(rotuloReproducao(false)).toBe('Tocar');
    expect(rotuloReproducao(true)).toBe('Pausar');
  });
});
