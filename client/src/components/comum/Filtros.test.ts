import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Filtros from './Filtros.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Filtros.svelte'), 'utf8');
}

function opcoes(markup: string): string[] {
  return [...markup.matchAll(/<option[^>]*>[\s\S]*?<\/option>/g)].map((achado) => achado[0]);
}

const filtros = [
  { id: 'hi-res', rotulo: 'Hi-Res', ativo: true },
  { id: 'lossless', rotulo: 'Lossless', ativo: false },
];

const ordenacoes = [
  { id: 'recentes', rotulo: 'Mais recentes' },
  { id: 'titulo', rotulo: 'Título' },
];

describe('Filtros', () => {
  it('desenha chips com aria-pressed pelo estado', () => {
    const { body } = render(Filtros, {
      props: { filtros, aoAlternar: () => {} },
    });

    expect(body).toContain('Hi-Res');
    expect(body).toContain('Lossless');
    expect(body).toContain('aria-pressed="true"');
    expect(body).toContain('aria-pressed="false"');
    expect(body).toContain('type="button"');
  });

  it('sem filtros não sobra chip', () => {
    const { body } = render(Filtros, {
      props: { filtros: [], aoAlternar: () => {} },
    });

    expect(body).not.toContain('<button');
    expect(body).not.toContain('<li');
  });

  it('menu de ordem só existe com opções e callback', () => {
    const semOpcoes = render(Filtros, {
      props: { filtros, aoAlternar: () => {}, aoOrdenar: () => {} },
    }).body;
    expect(semOpcoes).not.toContain('<select');

    const semCallback = render(Filtros, {
      props: { filtros, aoAlternar: () => {}, ordenacoes },
    }).body;
    expect(semCallback).not.toContain('<select');

    const opcoesVazias = render(Filtros, {
      props: { filtros, aoAlternar: () => {}, ordenacoes: [], aoOrdenar: () => {} },
    }).body;
    expect(opcoesVazias).not.toContain('<select');

    const completo = render(Filtros, {
      props: { filtros, aoAlternar: () => {}, ordenacoes, aoOrdenar: () => {} },
    }).body;
    expect(completo).toContain('<select');
    expect(completo).toContain('Mais recentes');
    expect(completo).toContain('Título');
  });

  it('marca a ordem atual só quando ela existe na lista', () => {
    const comOrdem = render(Filtros, {
      props: {
        filtros,
        aoAlternar: () => {},
        ordenacoes,
        ordemAtual: 'titulo',
        aoOrdenar: () => {},
      },
    }).body;

    const marcadas = opcoes(comOrdem).filter((opcao) => opcao.includes('selected'));
    expect(marcadas.length).toBe(1);
    expect(marcadas[0]).toContain('Título');

    const semOrdem = render(Filtros, {
      props: {
        filtros,
        aoAlternar: () => {},
        ordenacoes,
        ordemAtual: 'desconhecida',
        aoOrdenar: () => {},
      },
    }).body;

    expect(opcoes(semOrdem).some((opcao) => opcao.includes('selected'))).toBe(false);
  });

  it('tripwire: chip alterna pelo id e a ordem sai pelo valor escolhido', () => {
    const origem = fonte();

    expect(origem).toContain('aoAlternar(filtro.id)');
    expect(origem).toContain('aoOrdenar?.(elemento.value)');
    expect(origem).toContain('aria-pressed');
    expect(origem).not.toContain('{@html}');
  });
});
