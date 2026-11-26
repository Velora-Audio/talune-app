import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./Icone.svelte', import.meta.url), 'utf8');

describe('Icone', () => {
  it('registra o glifo de reticências do Boxicons', () => {
    expect(fonte).toContain("reticencias: 'bx-dots-horizontal'");
  });

  it('expõe reticências como nome de glifo', () => {
    expect(fonte).toContain("'reticencias'");
  });

  it('registra as reticências arredondadas sem trocar o glifo das reticências', () => {
    expect(fonte).toContain("'reticencias-arredondadas'");
    expect(fonte).toContain("'reticencias-arredondadas': 'bx-dots-horizontal-rounded'");
    expect(fonte).toContain("reticencias: 'bx-dots-horizontal'");
  });

  it('guarda um glifo para cada sentido do recolher', () => {
    expect(fonte).toContain("recolher: 'bx-arrow-from-left'");
    expect(fonte).toContain("expandir: 'bx-arrow-from-right'");
  });

  it('tem um tamanho pequeno de 16px para o toggle do trilho', () => {
    expect(fonte).toContain("tamanho?: 'padrao' | 'medio' | 'pequeno'");
    expect(fonte).toMatch(/\[data-tamanho='pequeno'\] \{\s*inline-size: var\(--tl-space-lg\);\s*block-size: var\(--tl-space-lg\)/);
  });

  it('tem um tamanho medio de 18px para o hamburger da barra', () => {
    expect(fonte).toMatch(/\[data-tamanho='medio'\] \{\s*inline-size: calc\(var\(--tl-space-lg\) \+ var\(--tl-space-xxs\)\);\s*block-size: calc\(var\(--tl-space-lg\) \+ var\(--tl-space-xxs\)\)/);
  });

  it('registra o glifo de explícito como selo cheio com E vazado', () => {
    expect(fonte).toContain("nome === 'explicito'");
    expect(fonte).toContain('fill-rule="evenodd"');
    expect(fonte).toContain('M9 8h6v2H11v1h3v2H11v1h4v2H9Z');
    expect(fonte).toContain('M20 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2M9 8');
  });

  it('usa a fonte do Boxicons sem importar componente por ícone', () => {
    expect(fonte).not.toContain('@boxicons/svelte');
    expect(fonte).toContain("cheio ? 'bxf' : 'bx'");
  });

  it('play usa sempre a versão cheia do glifo', () => {
    expect(fonte).toContain("SEMPRE_PREENCHIDOS: ReadonlySet<string> = new Set(['tocar'])");
    expect(fonte).toContain('preenchido || SEMPRE_PREENCHIDOS.has(nome)');
  });

  it('usa vetor próprio só para explícito; o resto é classe da fonte', () => {
    expect(fonte).not.toContain('bx-tag');
    expect(fonte).toContain('class="vetor"');
  });

  it('mapeia volume, conta e biblioteca para classes verificadas no core', () => {
    expect(fonte).toContain("'volume-mudo': 'bx-volume-mute'");
    expect(fonte).toContain("'volume-baixo': 'bx-volume-low'");
    expect(fonte).toContain("'volume-alto': 'bx-volume-full'");
    expect(fonte).toContain("conta: 'bx-user'");
    expect(fonte).toContain("biblioteca: 'bx-music-library'");
    expect(fonte).toContain("ajustes: 'bx-cog'");
    expect(fonte).toContain("entrar: 'bx-enter'");
    expect(fonte).toContain("aviso: 'bx-alert-triangle'");
  });

  it('usa o glifo queue no botão da fila de reprodução', () => {
    expect(fonte).toContain("fila: 'bx-queue'");
  });

  it('mapeia as nove áreas da coleção para glifos do Boxicons', () => {
    expect(fonte).toContain("radio: 'bx-radio'");
    expect(fonte).toContain("'lista-musica': 'bx-list-music'");
    expect(fonte).toContain("album: 'bx-album-covers'");
    expect(fonte).toContain("video: 'bx-movie-play'");
    expect(fonte).toContain("artista: 'bx-microphone-alt-2'");
    expect(fonte).toContain("compras: 'bx-shopping-bag-alt'");
    expect(fonte).toContain("salvar: 'bx-bookmark-alt'");
    expect(fonte).toContain("baixados: 'bx-arrow-to-bottom'");
    expect(fonte).toContain("musica: 'bx-music'");
  });
});
