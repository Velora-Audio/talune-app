import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import { createRawSnippet, type ComponentProps } from 'svelte';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import Trilho, {
  calcularDeslocamentoDoTrilho,
  calcularInicioMaximo,
  calcularPassoDoCartao,
  criarAgendadorDeQuadro,
  destinoFaixaNoAlbum,
  fatiarJanela,
  type ItemTrilho,
} from './Trilho.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'Trilho.svelte'), 'utf8');
}

function fonteDaSeta(): string {
  return readFileSync(join(aqui, 'SetaNavegacao.svelte'), 'utf8');
}

function fonteDoSegmentado(): string {
  return readFileSync(join(aqui, 'Segmentado.svelte'), 'utf8');
}

function fonteDoVerTudo(): string {
  return readFileSync(join(aqui, 'VerTudo.svelte'), 'utf8');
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

  it('só mostra ver tudo quando existe destino', () => {
    expect(corpo()).not.toContain('Ver tudo');
    expect(corpo({ verTudo: '#/search' })).toContain('>Ver tudo</a>');
  });

  it('ver tudo é link com nome acessível pelo título da seção', () => {
    const body = corpo({ verTudo: '#/search' });

    expect(body).toContain('href="#/search"');
    expect(body).toContain('aria-label="Ver tudo em Feito para você"');
  });

  it('esconde título e subtítulo sem perder a navegação por setas', () => {
    const body = corpo({
      tituloVisivel: false,
      subtitulo: 'Selecionado para esta noite',
      verTudo: '#/search',
    });
    const cabecalho = body.split('<ul')[0];

    expect(cabecalho).not.toContain('<h2');
    expect(cabecalho).not.toContain('class="subtitulo');
    expect(cabecalho).not.toContain('class="rotulos');
    expect(body).toContain('aria-label="Anterior: Feito para você"');
    expect(body).toContain('aria-label="Próximo: Feito para você"');
    expect(body).toContain('aria-label="Feito para você"');
    expect(body).toContain('aria-label="Ver tudo em Feito para você"');
  });

  it('liga o play de cada item quando existe callback de tocar', () => {
    expect(corpo()).not.toContain('Reproduzir');
    expect(corpo({ aoTocarItem: () => {} }).match(/Reproduzir /g)).toHaveLength(2);
  });

  it('marca o cartão em reprodução como ocupado e deixa os demais livres', () => {
    const body = corpo({ aoTocarItem: () => {}, ocupadoId: 'a' });

    expect(body.match(/aria-busy="true"/g)).toHaveLength(1);
    expect(body).toContain('aria-label="Abrir Maré de Vidro"');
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

  it('mede o passo como a largura de um cartão mais a folga', () => {
    expect(calcularPassoDoCartao(180, 12)).toBe(192);
    expect(calcularPassoDoCartao(180, 0)).toBe(180);
    expect(calcularPassoDoCartao(180, -8)).toBe(180);
    expect(calcularPassoDoCartao(0, 12)).toBe(0);
    expect(calcularPassoDoCartao(Number.NaN, 12)).toBe(0);
    expect(calcularPassoDoCartao(180, Number.NaN)).toBe(0);
  });

  it('avança e volta exatamente um cartão por clique', () => {
    const passo = calcularPassoDoCartao(180, 12);

    expect(calcularDeslocamentoDoTrilho(0, passo, 1000, 1)).toBe(192);
    expect(calcularDeslocamentoDoTrilho(192, passo, 1000, 1)).toBe(384);
    expect(calcularDeslocamentoDoTrilho(384, passo, 1000, -1)).toBe(192);
    expect(calcularDeslocamentoDoTrilho(192, passo, 1000, -1)).toBe(0);
  });

  it('trava o deslocamento nas bordas do trilho', () => {
    expect(calcularDeslocamentoDoTrilho(960, 192, 1000, 1)).toBe(1000);
    expect(calcularDeslocamentoDoTrilho(0, 192, 1000, -1)).toBe(0);
    expect(calcularDeslocamentoDoTrilho(1200, 192, 1000, 1)).toBe(1000);
    expect(calcularDeslocamentoDoTrilho(500, 0, 1000, 1)).toBe(500);
    expect(calcularDeslocamentoDoTrilho(500, 192, 0, 1)).toBe(0);
    expect(calcularDeslocamentoDoTrilho(Number.NaN, 192, 1000, 1)).toBe(192);
  });

  it('mede o cartão no DOM e recalcula quando o trilho muda de largura', () => {
    const origem = fonte();

    expect(origem).toContain('calcularPassoDoCartao');
    expect(origem).toContain('calcularDeslocamentoDoTrilho');
    expect(origem).toContain('getBoundingClientRect');
    expect(origem).toContain('columnGap');
    expect(origem).toContain('ResizeObserver');
    expect(origem).not.toContain('clientWidth * direcao');
  });

  it('usa o link compartilhado de ver tudo', () => {
    const origem = fonte();
    const link = fonteDoVerTudo();

    expect(origem).toContain("from './VerTudo.svelte'");
    expect(origem).toContain('<VerTudo');
    expect(link).toContain('text-decoration: underline');
  });

  it('mostra a capa no cabeçalho quando o molde chega, e nada quando falta', () => {
    const cabecalhoSemMolde = corpo().split('<ul')[0];

    expect(cabecalhoSemMolde).not.toContain('<img');

    const cabecalhoComMolde = corpo({ images: { url: '', sizes: [160, 320] } }).split('<ul')[0];

    expect(cabecalhoComMolde).toContain('<img');
    expect(cabecalhoComMolde).toContain('image%2F160%2Fcapa%2Fb');
  });

  it('repassa o molde de capa aos cartões: sem molde não há imagem, com molde há', () => {
    expect(corpo()).not.toContain('<img');

    const comMolde = corpo({ images: { url: '', sizes: [160, 320] } });
    expect(comMolde).toContain('<img');
    expect(comMolde).toContain('image%2F320%2Fcapa%2Fb');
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
    const seta = fonteDaSeta();
    const segmentado = fonteDoSegmentado();
    const body = corpo();

    expect(body).toContain('aria-label="Anterior: Feito para você"');
    expect(body).toContain('aria-label="Próximo: Feito para você"');
    expect(body).toContain('aria-controls="');
    expect(body).toContain('role="group"');
    expect(origem).toContain('<Segmentado rotulo={t(dicio, \'comum.navegacao-de\', { titulo })} papel="group">');
    expect(origem).toContain('aoClicar={voltar}');
    expect(origem).toContain('aoClicar={avancar}');
    expect(origem).toContain('<SetaNavegacao');
    expect(origem).toContain('sentido="voltar"');
    expect(origem).toContain('sentido="avancar"');
    expect(body).toContain('bx-chevron-left');
    expect(body).toContain('bx-chevron-right');
    expect(seta).toContain(':focus-visible');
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
    expect(origem).not.toContain("addEventListener('wheel'");
    expect(css).not.toContain('mandatory');
    expect(css).not.toMatch(/(?<!over)scroll-behavior/);
    expect(css).toContain('scroll-snap-type: inline proximity');
    expect(css).not.toContain('.seta');
    expect(css).not.toContain('position: absolute');
  });

  it('suaviza a rolagem só sem preferência por menos movimento', () => {
    const origem = fonte();
    const css = origem.slice(origem.indexOf('<style>'));

    expect(origem).toContain("behavior: movimentoReduzido() ? 'auto' : 'smooth'");
    expect(origem).toContain("matchMedia('(prefers-reduced-motion: reduce)')");
    expect(css).not.toContain('scroll-behavior: smooth');
  });
});

describe('agendador de quadro', () => {
  function agendaFalsa() {
    const fila: Array<() => void> = [];
    const cancelados: number[] = [];
    let proximo = 1;
    const agenda = criarAgendadorDeQuadro(
      (acao) => {
        fila.push(acao);
        return proximo++;
      },
      (id) => {
        cancelados.push(id);
      },
    );
    return { agenda, fila, cancelados };
  }

  it('coalesce chamadas do mesmo quadro em uma execução', () => {
    const { agenda, fila } = agendaFalsa();
    let chamadas = 0;
    agenda.agendarAcao(() => {
      chamadas += 1;
    });
    agenda.agendarAcao(() => {
      chamadas += 10;
    });

    expect(fila).toHaveLength(1);
    fila[0]?.();
    expect(chamadas).toBe(10);
  });

  it('liberar cancela o quadro pendente e descarta a ação', () => {
    const { agenda, fila, cancelados } = agendaFalsa();
    let chamadas = 0;
    agenda.agendarAcao(() => {
      chamadas += 1;
    });
    agenda.liberar();

    expect(cancelados).toHaveLength(1);
    expect(fila).toHaveLength(1);
    expect(chamadas).toBe(0);
  });
});

describe('rolagem passiva', () => {
  it('usa listener passivo com cleanup e sem onscroll inline', () => {
    const origem = fonte();

    expect(origem).toContain('{ passive: true }');
    expect(origem).toContain('removeEventListener');
    expect(origem).not.toContain('onscroll={aoRolar}');
  });
});
