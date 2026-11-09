import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Filtros, { descreverContagem, formatarContagem } from './Filtros.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Filtros.svelte'), 'utf8');
}

function opcoes(markup: string): string[] {
  return [...markup.matchAll(/<option[^>]*>[\s\S]*?<\/option>/g)].map((achado) => achado[0]);
}

const filtros = [
  { id: 'hi-res', rotulo: 'Hi-Res', ativo: true, contagem: 312 },
  { id: 'lossless', rotulo: 'Lossless', ativo: false, contagem: 0 },
];

const ordenacoes = [
  { id: 'recentes', rotulo: 'Mais recentes' },
  { id: 'titulo', rotulo: 'Título' },
];

describe('Filtros', () => {
  it('desenha abas com aria-selected e roving tabindex', () => {
    const { body } = render(Filtros, {
      props: { filtros, aoAlternar: () => {} },
    });

    expect(body).toContain('role="tablist"');
    expect(body).toContain('role="tab"');
    expect(body).toContain('Hi-Res');
    expect(body).toContain('Lossless');
    expect(body).toContain('aria-selected="true"');
    expect(body).toContain('aria-selected="false"');
    expect(body).toContain('tabindex="0"');
    expect(body).toContain('tabindex="-1"');
    expect(body).toContain('type="button"');
  });

  it('mostra a contagem formatada e descreve para leitor de tela', () => {
    const { body } = render(Filtros, {
      props: { filtros, aoAlternar: () => {} },
    });

    expect(body).toContain('312');
    expect(body).toContain('aria-label="Hi-Res: 312 resultados"');
    expect(body).toContain('aria-label="Lossless: nenhum resultado"');
    expect(formatarContagem(2480)).toBe('2.480');
    expect(descreverContagem(0)).toBe('nenhum resultado');
    expect(descreverContagem(1)).toBe('1 resultado');
    expect(descreverContagem(2)).toBe('2 resultados');
  });

  it('liga a aba ao painel e nomeia a lista quando recebe os ids', () => {
    const { body } = render(Filtros, {
      props: {
        filtros,
        aoAlternar: () => {},
        rotulo: 'Filtros por categoria',
        idPrefixo: 'busca-aba',
        painelId: 'busca-painel',
      },
    });

    expect(body).toContain('aria-label="Filtros por categoria"');
    expect(body).toContain('id="busca-aba-hi-res"');
    expect(body).toContain('id="busca-aba-lossless"');
    expect(body).toContain('aria-controls="busca-painel"');
  });

  it('sem contagem não inventa número', () => {
    const { body } = render(Filtros, {
      props: {
        filtros: [
          { id: 'a', rotulo: 'Alfa', ativo: true },
          { id: 'b', rotulo: 'Beta', ativo: false },
        ],
        aoAlternar: () => {},
      },
    });

    expect(body).not.toContain('resultado');
    expect(body).not.toContain('aria-label="Alfa:');
  });

  it('sem filtros não sobra aba', () => {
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

  it('tripwire: teclado move a seleção e a ordem sai pelo valor escolhido', () => {
    const origem = fonte();

    expect(origem).toContain('aoAlternar(filtro.id)');
    expect(origem).toContain('aoOrdenar?.(elemento.value)');
    expect(origem).toContain("evento.key !== 'ArrowRight'");
    expect(origem).toContain('proxima.focus()');
    expect(origem).toContain('aria-selected');
    expect(origem).not.toContain('aria-pressed');
    expect(origem).not.toContain('{@html}');
  });
});
