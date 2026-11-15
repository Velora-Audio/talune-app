import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./ArtistSection.svelte', import.meta.url), 'utf8');

describe('página de discografia do artista', () => {
  it('carrega a seção pelo artista e pagina por catalog.more', () => {
    expect(fonte).toContain('catalogArtist(rotaId)');
    expect(fonte).toContain('catalogMore(cursor)');
    expect(fonte).toContain('pagina.sections.find');
    expect(fonte).toContain('mesclarItens(estado.itens');
  });

  it('oferece carregar mais acessível e carregamento ao chegar perto do fim', () => {
    expect(fonte).toContain('carregar-mais');
    expect(fonte).toContain('IntersectionObserver');
    expect(fonte).toContain('bind:this={sentinela}');
    expect(fonte).toContain('estado.cursor');
  });

  it('cobre carregando, erro com retry e vazio', () => {
    expect(fonte).toContain('esqueleto');
    expect(fonte).toContain('role="status"');
    expect(fonte).toContain('role="alert"');
    expect(fonte).toContain('tentar-de-novo');
    expect(fonte).toContain('Vazio');
    expect(fonte).toContain('discografia.naoEncontrada');
  });

  it('toca a seção com a origem de seção do contrato, sem sortear na UI', () => {
    expect(fonte).toContain("tocarLista(");
    expect(fonte).toContain('origemDaSecao(');
    expect(fonte).not.toContain('Math.random');
    expect(fonte).not.toContain('.sort(');
  });

  it('usa grade para discografia e lista para as mais tocadas', () => {
    expect(fonte).toContain('<Cartao');
    expect(fonte).toContain('<LinhaFaixa');
    expect(fonte).toContain('ehLista');
    expect(fonte).toContain('totalTexto');
  });

  it('não injeta HTML nem duplica o tipo do protocolo', () => {
    expect(fonte).not.toContain('{@html}');
    expect(fonte).not.toContain('startsWith(');
    expect(fonte).toContain("from '../lib/ipc/types'");
  });
});
