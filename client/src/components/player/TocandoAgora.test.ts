import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { FotoFaixa } from '../../lib/tocador/Tocador.svelte';
import type { TocadorDaTela } from '../../lib/tocador/tocandoAgora.svelte';
import TocandoAgora from './TocandoAgora.svelte';

const fonte = readFileSync(new URL('./TocandoAgora.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));
const semMovimento = css.slice(0, css.indexOf('@media (prefers-reduced-motion: no-preference)'));

const CAPA_PEQUENA = 'talune-cover://localhost/image%2F160%2Fab%2Fcd';
const CAPA_GRANDE = 'talune-cover://localhost/image%2F640%2Fab%2Fcd';

function foto(parcial: Partial<FotoFaixa> = {}): FotoFaixa {
  return {
    idFaixa: '14234195',
    titulo: 'Maré Alta',
    artista: 'Vidro',
    album: 'Maré de Vidro',
    artistaId: 'art-3',
    albumId: 'alb-7',
    artistas: [],
    capa: CAPA_PEQUENA,
    capaGrande: CAPA_GRANDE,
    ...parcial,
  };
}

function tocador(parcial: Partial<TocadorDaTela> = {}): TocadorDaTela {
  return {
    faixaId: '14234195',
    foto: foto(),
    tocando: true,
    embaralhado: false,
    repeat: null,
    qualidadeTier: 'lossless',
    exibicaoMs: 30_000,
    duracaoMs: 200_000,
    fracao: 0.15,
    erro: null,
    alternarReproducao: () => Promise.resolve(),
    anterior: () => Promise.resolve(),
    proxima: () => Promise.resolve(),
    alternarEmbaralhamento: () => Promise.resolve(),
    alternarRepeticao: () => Promise.resolve(),
    pedirSeekVisual: () => undefined,
    confirmarSeek: () => undefined,
    cancelarSeek: () => undefined,
    ...parcial,
  };
}

function tela(parcial: Partial<TocadorDaTela> = {}, aberta = true) {
  return render(TocandoAgora, {
    props: {
      tocador: tocador(parcial),
      aberta,
      aoFechar: () => undefined,
    },
  });
}

describe('TocandoAgora', () => {
  it('mostra só a capa grande: nenhum metadado da faixa na tela', () => {
    const { body } = tela();

    expect(body).toContain(`src="${CAPA_GRANDE}"`);
    expect(body).not.toContain(CAPA_PEQUENA);
    expect(body).not.toContain('Maré Alta');
    expect(body).not.toContain('Vidro');
    expect(body).not.toContain('Maré de Vidro');
    expect(body).not.toContain('<a ');
    expect(body).not.toContain('tipo=artist');
    expect(body).not.toContain('tipo=album');
  });

  it('sem foto o espaço da capa mostra o glifo, sem imagem nem texto inventado', () => {
    const { body } = tela({ foto: null });

    expect(body).not.toContain('<img');
    expect(body).not.toContain('Carregando');
    expect(body).not.toContain('Título indisponível');
  });

  it('sem faixa também desenha só o glifo', () => {
    const { body } = tela({ faixaId: '', foto: null });

    expect(body).not.toContain('<img');
    expect(body).not.toContain('Nada tocando');
  });

  it('é diálogo modal, rotulado sem escrever o título na tela', () => {
    const { body } = tela();

    expect(body).toContain('role="dialog"');
    expect(body).toContain('aria-modal="true"');
    expect(body).toContain('aria-label="Tocando agora"');
    expect(body).not.toContain('>Tocando agora<');
    expect(fonte).toContain('inset: 0');
    expect(fonte).not.toContain('inset-block-end: var(--tl-size-player-bar)');
    expect(fonte).not.toContain('showModal()');
    expect(fonte).not.toContain('<Controles');
  });

  it('as abas ficam na faixa da barra de título, logo abaixo dos botões de janela', () => {
    expect(css).toContain('  .topo {\n    position: absolute;');
    expect(css).toContain('inset-block-start: var(--tl-size-player-action)');
    expect(css).toContain('inset-inline: var(--tl-space-none)');
    expect(css).toContain('padding-inline: var(--tl-space-md)');
    expect(css).toContain('pointer-events: none');
    expect(css).toContain('.topo > * {');
    expect(css).not.toContain('* 3 + var(--tl-space-md)');
    expect(fonte).toContain("data-janela={custom ? 'custom' : 'nativa'}");
  });

  function profundidade(seletor: string): number {
    const indice = css.indexOf(`\n  ${seletor} {`);
    if (indice < 0) throw new Error(`regra ausente: ${seletor}`);
    let nivel = 0;
    for (const caractere of css.slice(0, indice)) {
      if (caractere === '{') nivel += 1;
      if (caractere === '}') nivel -= 1;
    }
    return nivel;
  }

  it('as abas, o fechar e a capa valem em qualquer largura, fora de media query', () => {
    let chaves = 0;
    for (const caractere of css) {
      if (caractere === '{') chaves += 1;
      if (caractere === '}') chaves -= 1;
    }

    expect(chaves).toBe(0);
    expect(profundidade('.aba')).toBe(0);
    expect(profundidade('.fechar')).toBe(0);
    expect(profundidade('.miolo')).toBe(0);
    expect(profundidade('.capa')).toBe(0);
  });

  it('a tela recorta em vez de rolar, como a vista da referência', () => {
    expect(css).toContain('overflow: clip');
    expect(css).not.toContain('overflow: auto');
  });

  it('as abas ficam no topo à direita, como no TIDAL: fila como texto e Letras alternável', () => {
    const { body } = tela();

    expect(body).toContain('>Fila de reprodução<');
    expect(body).toContain('>Letras<');
    expect(body).not.toMatch(/disabled[^>]*>Letras</);
    expect(fonte).toContain('letraGet');
    expect(fonte).toContain('linhaAtiva');
    expect(fonte).not.toContain('nome="fila"');
  });

  it('a fila é o painel da barra, por cima da tela cheia, e a tela abre espaço para ele', () => {
    const { body } = tela();

    expect(body).toContain('aria-pressed="false"');
    expect(fonte).toContain('filaPainel.alternar()');
    expect(fonte).toContain("data-fila={filaPainel.aberta ? '' : undefined}");
    expect(css).toContain('.camada[data-fila] .painel');
    expect(css).toContain(
      'padding-inline-end: calc(var(--tl-size-queue-panel) + var(--tl-space-xl))',
    );
    expect(fonte).not.toContain('FilaEmbutida');
    expect(body).not.toContain('aria-label="Fila de reprodução"');
  });

  it('com a fila aberta, o Tab alcança o painel em vez de ficar preso no diálogo', () => {
    expect(fonte).toContain('[data-fila-painel]');
    expect(fonte).toContain('filaPainel.aberta) raizes.push');
  });

  it('o fundo cobre a janela inteira para o player ficar transparente por cima', () => {
    expect(css).toContain('background: transparent');
    expect(css).toContain('position: fixed');
    expect(css).toContain('min-block-size: 100dvb');
  });

  it('tem botão de fechar com nome acessível, com o glifo de minimizar', () => {
    const { body } = tela();

    expect(body).toContain('aria-label="Fechar Tocando agora"');
    expect(fonte).toContain('nome="minimizar"');
    expect(fonte).toContain('aoFechar()');
  });

  it('leva o foco ao fechar ao abrir e mantém o Tab dentro do diálogo', () => {
    expect(fonte).toMatch(/\{@attach focar\}/);
    expect(fonte).toContain('.focus()');
    expect(fonte).toContain("evento.key === 'Tab'");
    expect(fonte).toContain('prenderFoco');
  });

  it('Esc fecha e clique no fundo fecha, mas o conteúdo não fecha', () => {
    expect(fonte).toContain("evento.key === 'Escape'");
    expect(fonte).toContain('evento.defaultPrevented');
    expect(fonte).toContain('evento.target !== caixa');
    expect(fonte).toContain('onclick={() => aoFechar()}');
    expect(fonte).toContain('aoFechar()');
  });

  it('fechada não renderiza camada nenhuma', () => {
    const { body } = tela({}, false);

    expect(body).not.toContain('role="dialog"');
    expect(body).not.toContain('<img');
  });

  it('não desenha transporte próprio; a barra de baixo continua dona dos controles', () => {
    expect(fonte).not.toContain("import Controles from './Controles.svelte'");
    expect(fonte).not.toContain("import Progresso from './Progresso.svelte'");
    expect(fonte).not.toContain('<Controles');
    expect(fonte).not.toContain('<Progresso');
    expect(fonte).not.toContain('queuePlay');
  });

  it('não desenha metadado nem link da faixa na tela', () => {
    expect(fonte).not.toContain('linksDaFaixa');
    expect(fonte).not.toContain('encodeURIComponent');
    expect(fonte).not.toContain('class="texto"');
  });

  it('o fundo é a própria capa, com blur e saturação de token', () => {
    expect(fonte).toContain('{#key capa}');
    expect(css).toContain('filter: blur(var(--tl-size-player-blur)) saturate(1.3)');
    expect(css).toContain('scale: 1.2');
    expect(css).toContain('var(--tl-color-scrim)');
    expect(css).toContain('var(--tl-color-now-playing-tint)');
    expect(css).toContain('var(--tl-size-now-playing-cover)');
  });

  it('a capa é limitada pela altura livre e pela largura disponível, e fica centrada', () => {
    expect(css).toContain('--altura-miolo: calc(');
    expect(css).toContain('calc(var(--altura-miolo) * 0.63)');
    expect(css).toContain('inline-size: var(--capa-lado)');
    expect(css).toContain('place-items: center');
    expect(css).not.toContain('max(var(--tl-space-none)');
    expect(css).not.toContain('50vi - var(--tl-space-none)');
  });

  it('nenhuma cor nem tamanho literal no CSS do componente', () => {
    const semPendencia = css
      .split('\n')
      .filter((linha) => !linha.includes('token-pendente'))
      .join('\n');

    expect(semPendencia).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(semPendencia).not.toMatch(/\b(?:rgba?|hsla?)\(/);
    expect(semPendencia).not.toContain('oklch(');
    expect(semPendencia).not.toMatch(/(?<![\w-])\d+(?:\.\d+)?(?:px|rem|ms)\b/);
  });

  it('entrada e deriva só com movimento permitido', () => {
    expect(css).toContain('@media (prefers-reduced-motion: no-preference)');
    expect(semMovimento).not.toContain('animation');
    expect(semMovimento).not.toContain('transition');
    expect(css).toContain('@keyframes');
    expect(css).toContain('var(--tl-motion-');
  });

  it('as letras montam o painel lateral com busca e retry', () => {
    const { body } = tela();

    expect(body).toContain('>Letras<');
    expect(fonte).toContain('PainelLetras');
    expect(fonte).toContain('letraGet');
    expect(fonte).toContain('linhaAtiva');
    expect(fonte).toContain('aoBuscar');
    expect(fonte).toContain('aoRecarregar');
    expect(fonte).toContain('confirmarSeek');
    expect(body).not.toContain('data-linha-ativa');
  });

  it('o botão Compartilhar monta o modal com link e incorporação', () => {
    const { body } = tela();

    expect(body).toContain('>Compartilhar<');
    expect(fonte).toContain('ModalCompartilhar');
    expect(fonte).toContain('share.abrir');
    expect(fonte).toContain('<iframe');
    expect(fonte).not.toContain('encodeURIComponent');
    expect(body.match(/role="dialog"/g)).toHaveLength(1);
  });

  it('o Esc fecha na ordem modal, letras e tela', () => {
    const modal = fonte.indexOf('compartilharAberto = false');
    const letras = fonte.indexOf('letrasAbertas = false');
    const fechar = fonte.indexOf('aoFechar()', modal);

    expect(modal).toBeGreaterThan(-1);
    expect(letras).toBeGreaterThan(modal);
    expect(fechar).toBeGreaterThan(letras);
  });
});
