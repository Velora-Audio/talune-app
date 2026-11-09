import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import { createRawSnippet, type ComponentProps } from 'svelte';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import Trilho, {
  calcularInicioMaximo,
  destinoDaPagina,
  destinoFaixaNoAlbum,
  fatiarJanela,
  limitarRolagem,
  podeRolar,
  rolagemMaxima,
  type ItemTrilho,
} from './Trilho.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Trilho.svelte'), 'utf8');
}

function fonteDoBotao(): string {
  return readFileSync(join(aqui, 'BotaoSegmentado.svelte'), 'utf8');
}

function fonteDoSegmentado(): string {
  return readFileSync(join(aqui, 'Segmentado.svelte'), 'utf8');
}

const ITENS: ItemTrilho[] = [
  { id: 'a', titulo: 'Maré de Vidro', subtitulo: 'Íris Cobalto · 2026', tipo: 'album' },
  { id: 'b', titulo: 'Cidade Submersa', imagemId: 'capa-b', tipo: 'artist' },
];

function corpo(parcial: Partial<ComponentProps<typeof Trilho>> = {}): string {
  const props = {
    titulo: 'Feito para você',
    itens: ITENS,
    aoAbrirItem: () => {},
    ...parcial,
  } as ComponentProps<typeof Trilho>;

  return render(Trilho, { props }).body;
}

describe('Trilho', () => {
  it('renderiza o cabeçalho e um cartão por item', () => {
    const body = corpo();

    expect(body).toContain('Feito para você');
    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('Cidade Submersa');
    expect(body.match(/aria-label="Abrir /g)).toHaveLength(2);
  });

  it('omite o subtítulo do cabeçalho quando ausente', () => {
    const cabecalho = corpo().split('<ul')[0];

    expect(cabecalho).not.toMatch(/class="subtitulo/);
    expect(corpo({ subtitulo: 'Selecionado para esta noite' }).split('<ul')[0]).toContain(
      'Selecionado para esta noite',
    );
  });

  it('só mostra ver tudo quando existe callback', () => {
    expect(corpo()).not.toContain('Ver tudo');
    expect(corpo({ verTudo: () => {} })).toContain('Ver tudo');
  });

  it('liga o play de cada item quando existe callback de tocar', () => {
    expect(corpo()).not.toContain('Reproduzir');
    expect(corpo({ aoTocarItem: () => {} }).match(/Reproduzir /g)).toHaveLength(2);
  });

  it('rola na horizontal sem forkar a barra global', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));

    expect(css).toContain('overflow-inline: auto');
    expect(css).not.toContain('scrollbar-width: none');
    expect(css).not.toMatch(/scrollbar-color:\s*(?:#|oklch\(|rgba?\()/);
  });

  it('não desenha nada quando a lista está vazia', () => {
    const body = corpo({ itens: [] });

    expect(body).not.toContain('<section');
    expect(body).not.toContain('Feito para você');
    expect(body).not.toContain('Ver tudo');
  });

  it('projeta o cartão do pai no lugar do cartão padrão', () => {
    const projetado = createRawSnippet<[ItemTrilho]>((item) => ({
      render: () => `<span class="projetado">${item().id}</span>`,
    }));

    const body = corpo({ cartao: projetado });

    expect(body).toContain('<span class="projetado">a</span>');
    expect(body).not.toContain('aria-label="Abrir');
  });

  it('anda de 1 em 1 com a janela sempre cheia', () => {
    expect(calcularInicioMaximo(14, 5)).toBe(9);
    expect(fatiarJanela(ITENS, 0, 5)).toHaveLength(2);
    expect(fatiarJanela(ITENS, 99, 5)).toHaveLength(2);
  });

  it('monta o destino da faixa dentro do álbum', () => {
    expect(destinoFaixaNoAlbum('alb-1', 'trk-9')).toBe('#/detail/alb-1?tipo=album&faixa=trk-9');
  });

  it('tripwire: leva o id do item para abrir e tocar', () => {
    const origem = fonte();

    expect(origem).toContain('aoAbrirItem(item.id, item.tipo, item.albumId');
    expect(origem).toContain('fatiarJanela');
    expect(origem).toContain('aoTocarItem');
    expect(origem).toContain('{@render cartao(item)}');
    expect(origem).not.toContain('{@html}');
  });

  it('põe os botões acima do trilho com rótulo, controle e foco', () => {
    const origem = fonte();
    const botao = fonteDoBotao();
    const segmentado = fonteDoSegmentado();
    const body = corpo();

    expect(body).toContain('aria-label="Anterior: Feito para você"');
    expect(body).toContain('aria-label="Próximo: Feito para você"');
    expect(body).toContain('aria-controls="');
    expect(body).toContain('role="group"');
    expect(origem).toContain('<Segmentado rotulo={`Navegação de ${titulo}`} papel="group">');
    expect(origem).toContain('aoClicar={voltar}');
    expect(origem).toContain('aoClicar={avancar}');
    expect(botao).toContain(':focus-visible');
    expect(segmentado).toContain('border-radius: var(--tl-radius-pill)');
    expect(segmentado).toContain('background-color: var(--tl-color-surface-raised)');
  });

  it('deixa os botões desabilitados quando o trilho não rolou', () => {
    const body = corpo();

    expect(body.match(/aria-label="Anterior: Feito para você"[^>]*disabled/g)).toHaveLength(1);
    expect(body.match(/aria-label="Próximo: Feito para você"[^>]*disabled/g)).toHaveLength(1);
  });

  it('não intercepta a roda nem sobrepõe setas na lista', () => {
    const origem = fonte();
    const css = origem.slice(origem.indexOf('<style>'));

    expect(origem).not.toContain('onwheel');
    expect(origem).not.toContain('deslocamentoDaRoda');
    expect(origem).not.toContain('preventDefault');
    expect(css).not.toContain('.seta');
    expect(css).not.toContain('position: absolute');
  });

  it('suaviza a rolagem só sem preferência por menos movimento', () => {
    const css = fonte().slice(fonte().indexOf('<style>'));
    const inicio = css.indexOf('@media (prefers-reduced-motion: no-preference)');
    const bloco = css.slice(inicio, css.indexOf('}', inicio) + 1);

    expect(inicio).toBeGreaterThan(-1);
    expect(bloco).toContain('scroll-behavior: smooth');
  });
});

describe('rolagem horizontal do trilho', () => {
  it('calcula o limite da rolagem sem passar dos extremos', () => {
    expect(rolagemMaxima(400, 1200)).toBe(800);
    expect(rolagemMaxima(400, 200)).toBe(0);
    expect(limitarRolagem(-20, 400, 1200)).toBe(0);
    expect(limitarRolagem(900, 400, 1200)).toBe(800);
  });

  it('página uma janela visível por clique', () => {
    expect(destinoDaPagina(0, 400, 1200, 1)).toBe(400);
    expect(destinoDaPagina(400, 400, 1200, 1)).toBe(800);
    expect(destinoDaPagina(800, 400, 1200, 1)).toBe(800);
    expect(destinoDaPagina(400, 400, 1200, -1)).toBe(0);
    expect(destinoDaPagina(0, 400, 1200, -1)).toBe(0);
    expect(fonte()).toContain(
      'no.scrollLeft = destinoDaPagina(no.scrollLeft, no.clientWidth, no.scrollWidth, direcao)',
    );
  });

  it('sabe quando cada seta fica ativa', () => {
    expect(podeRolar(0, 400, 1200, -1)).toBe(false);
    expect(podeRolar(0, 400, 1200, 1)).toBe(true);
    expect(podeRolar(800, 400, 1200, 1)).toBe(false);
    expect(podeRolar(800, 400, 1200, -1)).toBe(true);
    expect(podeRolar(0, 400, 400, 1)).toBe(false);
  });
});
