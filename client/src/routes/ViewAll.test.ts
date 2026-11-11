import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import ViewAll from './ViewAll.svelte';

const fonte = readFileSync(new URL('./ViewAll.svelte', import.meta.url), 'utf8');

describe('ver tudo da Home', () => {
  it('continua a listagem pelo cursor da seção com catalog_more', () => {
    expect(fonte).toContain("from '../lib/ipc/commands'");
    expect(fonte).toContain('catalogMore(');
    expect(fonte).toContain('nextCursor');
    expect(fonte).toContain('Carregar mais');
    expect(fonte).toContain('lerVerTudo(');
  });

  it('reaproveita cartão, esqueleto, falha e vazio comuns', () => {
    expect(fonte).toContain("from '../components/comum/Cartao.svelte'");
    expect(fonte).toContain("from '../components/comum/Esqueleto.svelte'");
    expect(fonte).toContain("from '../components/comum/Falha.svelte'");
    expect(fonte).toContain("from '../components/comum/Vazio.svelte'");
    expect(fonte).toContain('images={estado.imagens}');
    expect(fonte).toContain('imagemId={item.imagemId}');
  });

  it('abre o item pelo destino compartilhado com a Home', () => {
    expect(fonte).toContain('destinoDoItem(');
    expect(fonte).not.toContain('{@html}');
  });

  it('mantém só o h1 acessível, invisível, com a chave de foco da rota', () => {
    expect(fonte).toContain('class="tl-visualmente-oculto"');
    expect(fonte).toContain('data-focus-key="route-view-all"');
    expect(fonte).not.toContain('<h2');
    expect(fonte).not.toContain('<header');
    expect(fonte).not.toContain('class="titulo"');
    expect(fonte).not.toContain('class="descricao"');
  });

  it('renderiza o h1 invisível com o título padrão e o carregamento sem cursor na rota', () => {
    const body = render(ViewAll).body;

    expect(body).toMatch(/<h1[^>]*class="tl-visualmente-oculto"[^>]*>Ver tudo<\/h1>/);
    expect(body).toContain('data-focus-key="route-view-all"');
  });

  it('não dá ação de reprodução que a listagem não sustenta', () => {
    expect(fonte).not.toContain('aoTocar');
  });
});
