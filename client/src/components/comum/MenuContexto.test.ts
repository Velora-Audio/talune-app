import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import MenuContexto, {
  acaoDaTecla,
  apenasItens,
  estaDentroDoMenu,
  posicionarMenu,
  primeiroHabilitado,
  ultimoHabilitado,
  vizinhoHabilitado,
  type EntradaMenu,
} from './MenuContexto.svelte';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'MenuContexto.svelte'), 'utf8');
}

function estilo(): string {
  const origem = fonte();
  return origem.slice(origem.indexOf('<style>'));
}

const ENTRADAS: EntradaMenu[] = [
  { tipo: 'item', id: 'tocar', rotulo: 'Reproduzir agora', icone: 'tocar' },
  { tipo: 'item', id: 'seguir', rotulo: 'Tocar a seguir', icone: 'proxima' },
  {
    tipo: 'item',
    id: 'fila',
    rotulo: 'Adicionar à fila',
    icone: 'fila',
    desabilitado: true,
    motivo: 'Fila indisponível',
  },
  { tipo: 'separador', id: 'corte-1' },
  {
    tipo: 'item',
    id: 'link',
    rotulo: 'Copiar link',
    icone: 'avancar',
    atalho: 'Ctrl+C',
  },
  { tipo: 'item', id: 'bloquear', rotulo: 'Bloquear faixa', icone: 'favorito', perigo: true },
];

const ACIONAVEIS = ENTRADAS.length - 1;

interface Entrada {
  rotulo: string;
  titulo: string;
  subtitulo?: string | null;
  itens: EntradaMenu[];
  x?: number;
  y?: number;
  aoAcionar: (id: string) => void;
  aoFechar: () => void;
}

const BASE: Entrada = {
  rotulo: 'Opções de Fio de Luz',
  titulo: 'Fio de Luz',
  subtitulo: 'Íris Cobalto · Maré de Vidro',
  itens: ENTRADAS,
  aoAcionar: () => {},
  aoFechar: () => {},
};

function corpo(entrada: Entrada = BASE): string {
  return render(MenuContexto, { props: entrada }).body;
}

describe('MenuContexto — cabeçalho', () => {
  it('renderiza menu nomeado, título e subtítulo', () => {
    const body = corpo();

    expect(body).toContain('role="menu"');
    expect(body).toContain('aria-label="Opções de Fio de Luz"');
    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Íris Cobalto · Maré de Vidro');
  });

  it('omite o subtítulo quando vem nulo', () => {
    const body = corpo({ ...BASE, subtitulo: null });

    expect(body).not.toContain('Íris Cobalto');
    expect(body).not.toContain('data-subtitulo');
  });

  it('desenha a capa como decoração, sem texto alternativo', () => {
    const body = corpo();

    expect(body).toMatch(/class="capa[^"]*" aria-hidden="true"/);
  });
});

describe('MenuContexto — itens', () => {
  it('separador é entrada autônoma: um botão por item, contagem diferente da lista', () => {
    const body = corpo();

    expect(body.match(/role="menuitem"/g) ?? []).toHaveLength(ACIONAVEIS);
    expect(body.match(/type="button"/g) ?? []).toHaveLength(ACIONAVEIS);
    expect(ENTRADAS).toHaveLength(ACIONAVEIS + 1);
    expect(body.indexOf('Reproduzir agora')).toBeLessThan(body.indexOf('Tocar a seguir'));
    expect(body.indexOf('Tocar a seguir')).toBeLessThan(body.indexOf('Adicionar à fila'));
  });

  it('mostra o atalho em texto mono e o separador como hr', () => {
    const body = corpo();

    expect(body).toContain('Ctrl+C');
    expect(body).toMatch(/class="atalho[^"]*"/);
    expect(body.match(/<hr/g) ?? []).toHaveLength(1);
    expect(body).not.toContain('role="separator"');
  });

  it('item com estado selecionado vira menuitemradio com aria-checked e marca visual', () => {
    const body = corpo({
      ...BASE,
      itens: [
        { tipo: 'item', id: 'added', rotulo: 'Data de adição', selecionado: true },
        { tipo: 'item', id: 'alphabetical', rotulo: 'A–Z', selecionado: false },
        { tipo: 'item', id: 'sair', rotulo: 'Sair' },
      ],
    });

    expect(body.match(/role="menuitemradio"/g) ?? []).toHaveLength(2);
    expect(body.match(/role="menuitem"/g) ?? []).toHaveLength(1);
    expect(body.match(/aria-checked="true"/g) ?? []).toHaveLength(1);
    expect(body.match(/aria-checked="false"/g) ?? []).toHaveLength(1);
    expect(body.match(/class="marca[ "]/g) ?? []).toHaveLength(1);
  });

  it('marca o item perigoso com data-danger', () => {
    const body = corpo();

    expect(body.match(/data-danger="true"/g) ?? []).toHaveLength(1);
    expect(body).toContain('Bloquear faixa');
  });

  it('desabilita pelo atributo nativo, explica no title e na descrição oculta', () => {
    const body = corpo();

    expect(body).toContain('disabled');
    expect(body).toContain('aria-disabled="true"');
    expect(body).toContain('title="Fila indisponível"');
    expect(body.match(/title="/g) ?? []).toHaveLength(1);

    expect(body.match(/aria-describedby="/g) ?? []).toHaveLength(1);
    const descrito = body.match(/aria-describedby="([^"]+)"/)?.[1];
    expect(descrito).toBeTruthy();

    const motivo = body.match(new RegExp(`<span[^>]*id="${descrito}"[^>]*>`))?.[0] ?? '';
    expect(motivo).toContain('tl-visualmente-oculto');
    expect(body).toContain(`id="${descrito}"`);
  });

  it('entrega o rótulo como texto, nunca como HTML', () => {
    const body = corpo({
      ...BASE,
      itens: [{ tipo: 'item', id: 'bloquear', rotulo: '<b>Bloquear</b>', perigo: true }],
    });

    expect(body).toContain('&lt;b>Bloquear&lt;/b>');
    expect(body).not.toContain('<b>');
  });

  it('identifica cada item acionável pelo id, não pelo índice', () => {
    const body = corpo();

    expect(body).toContain('data-id="tocar"');
    expect(body).toContain('data-id="bloquear"');
    expect(body).not.toContain('data-indice');
  });
});

describe('MenuContexto — navegação', () => {
  it('filtra separador das funções puras', () => {
    expect(apenasItens(ENTRADAS).map((item) => item.id)).toEqual([
      'tocar',
      'seguir',
      'fila',
      'link',
      'bloquear',
    ]);
    expect(apenasItens([{ tipo: 'separador', id: 'corte' }])).toEqual([]);
  });

  it('abre no primeiro item habilitado', () => {
    expect(primeiroHabilitado(ENTRADAS)).toBe('tocar');
    expect(
      primeiroHabilitado([
        { tipo: 'separador', id: 'corte' },
        { tipo: 'item', id: 'a', rotulo: 'A', desabilitado: true },
        { tipo: 'item', id: 'b', rotulo: 'B' },
      ]),
    ).toBe('b');
    expect(primeiroHabilitado([])).toBeNull();
    expect(primeiroHabilitado([{ tipo: 'separador', id: 'corte' }])).toBeNull();
  });

  it('encontra o último item habilitado para o End', () => {
    expect(ultimoHabilitado(ENTRADAS)).toBe('bloquear');
    expect(
      ultimoHabilitado([
        { tipo: 'item', id: 'a', rotulo: 'A' },
        { tipo: 'separador', id: 'corte' },
        { tipo: 'item', id: 'b', rotulo: 'B', desabilitado: true },
      ]),
    ).toBe('a');
    expect(ultimoHabilitado([])).toBeNull();
    expect(ultimoHabilitado([{ tipo: 'separador', id: 'corte' }])).toBeNull();
  });

  it('seta para baixo e para cima pulam item desabilitado e separador', () => {
    expect(vizinhoHabilitado(ENTRADAS, 'tocar', 1)).toBe('seguir');
    expect(vizinhoHabilitado(ENTRADAS, 'seguir', 1)).toBe('link');
    expect(vizinhoHabilitado(ENTRADAS, 'link', -1)).toBe('seguir');
  });

  it('fecha o ciclo nas duas bordas', () => {
    expect(vizinhoHabilitado(ENTRADAS, 'bloquear', 1)).toBe('tocar');
    expect(vizinhoHabilitado(ENTRADAS, 'tocar', -1)).toBe('bloquear');
    expect(vizinhoHabilitado(ENTRADAS, null, 1)).toBe('tocar');
    expect(vizinhoHabilitado(ENTRADAS, null, -1)).toBe('bloquear');
  });

  it('sem item habilitado não existe destino', () => {
    const travados = ENTRADAS.map((entrada) =>
      entrada.tipo === 'item' ? { ...entrada, desabilitado: true } : entrada,
    );

    expect(vizinhoHabilitado(travados, 'tocar', 1)).toBeNull();
    expect(vizinhoHabilitado(travados, 'tocar', -1)).toBeNull();
    expect(primeiroHabilitado(travados)).toBeNull();
    expect(ultimoHabilitado(travados)).toBeNull();
  });

  it('Home e End saltam para as bordas habilitadas', () => {
    expect(acaoDaTecla('Home', ENTRADAS, 'link')).toEqual({ tipo: 'focar', id: 'tocar' });
    expect(acaoDaTecla('End', ENTRADAS, 'seguir')).toEqual({ tipo: 'focar', id: 'bloquear' });

    const travados = ENTRADAS.map((entrada) =>
      entrada.tipo === 'item' ? { ...entrada, desabilitado: true } : entrada,
    );
    expect(acaoDaTecla('Home', travados, null)).toBeNull();
    expect(acaoDaTecla('End', travados, null)).toBeNull();
  });

  it('converte tecla em ação de foco, acionamento ou fechamento', () => {
    expect(acaoDaTecla('ArrowDown', ENTRADAS, null)).toEqual({ tipo: 'focar', id: 'tocar' });
    expect(acaoDaTecla('ArrowDown', ENTRADAS, 'seguir')).toEqual({ tipo: 'focar', id: 'link' });
    expect(acaoDaTecla('ArrowUp', ENTRADAS, 'tocar')).toEqual({ tipo: 'focar', id: 'bloquear' });
    expect(acaoDaTecla('Enter', ENTRADAS, 'seguir')).toEqual({ tipo: 'acionar', id: 'seguir' });
    expect(acaoDaTecla('Escape', ENTRADAS, 'seguir')).toEqual({ tipo: 'fechar' });
    expect(acaoDaTecla('Tab', ENTRADAS, 'seguir')).toEqual({ tipo: 'fechar' });
  });

  it('item desabilitado nunca aciona', () => {
    expect(acaoDaTecla('Enter', ENTRADAS, 'fila')).toBeNull();
  });
});

describe('MenuContexto — posição', () => {
  const visao = { largura: 800, altura: 600 };

  it('cabe no canto e cede a altura restante ao menu', () => {
    expect(posicionarMenu({ x: 100, y: 100 }, { largura: 200, altura: 200 }, visao, 8)).toEqual({
      x: 100,
      y: 100,
      alturaMaxima: 492,
    });
  });

  it('inverte para cima quando não cabe abaixo', () => {
    expect(posicionarMenu({ x: 100, y: 590 }, { largura: 200, altura: 300 }, visao, 8)).toEqual({
      x: 100,
      y: 290,
      alturaMaxima: 302,
    });
  });

  it('inverte para a esquerda quando não cabe à direita', () => {
    expect(posicionarMenu({ x: 700, y: 100 }, { largura: 300, altura: 200 }, visao, 8)).toEqual({
      x: 400,
      y: 100,
      alturaMaxima: 492,
    });
  });

  it('desliza para dentro quando nem invertido cabe', () => {
    expect(posicionarMenu({ x: -50, y: -20 }, { largura: 200, altura: 200 }, visao, 8)).toEqual({
      x: 8,
      y: 8,
      alturaMaxima: 584,
    });

    expect(posicionarMenu({ x: 20, y: 400 }, { largura: 900, altura: 200 }, visao, 8)).toEqual({
      x: 8,
      y: 200,
      alturaMaxima: 392,
    });
  });

  it('menu maior que a janela fica preso à margem e limitado em altura', () => {
    expect(posicionarMenu({ x: 100, y: 200 }, { largura: 200, altura: 900 }, visao, 8)).toEqual({
      x: 100,
      y: 8,
      alturaMaxima: 584,
    });
  });

  it('nunca devolve altura negativa', () => {
    const posicao = posicionarMenu({ x: 0, y: 0 }, { largura: 10, altura: 10 }, { largura: 4, altura: 4 }, 8);

    expect(posicao.alturaMaxima).toBe(8);
  });
});

describe('MenuContexto — clique fora', () => {
  it('reconhece origem dentro e fora pelo closest', () => {
    const raiz = {} as Element;
    let seletor = '';
    const dentro = {
      closest: (consulta: string) => {
        seletor = consulta;
        return raiz;
      },
    } as unknown as Element;
    const fora = { closest: () => null } as unknown as Element;

    expect(estaDentroDoMenu(dentro, raiz)).toBe(true);
    expect(seletor).toBe('[data-menu-contexto]');
    expect(estaDentroDoMenu(fora, raiz)).toBe(false);
    expect(estaDentroDoMenu(null, raiz)).toBe(false);
    expect(estaDentroDoMenu(dentro, null)).toBe(false);
  });
});

describe('MenuContexto — acionamento e estilo', () => {
  it('tripwire: acionar entrega o id antes de fechar o menu', () => {
    const origem = fonte();
    const trecho = origem.slice(origem.indexOf('function acionar('), origem.indexOf('function aoTeclar('));

    expect(trecho).toContain('aoAcionar(id)');
    expect(trecho).toContain('fechar()');
    expect(trecho.indexOf('fechar()')).toBeGreaterThan(trecho.indexOf('aoAcionar(id)'));
  });

  it('tripwire: Escape consome o evento para o dialog de fora não fechar junto', () => {
    const origem = fonte();

    expect(origem).toContain('evento.preventDefault()');
    expect(origem).toContain('evento.stopPropagation()');
  });

  it('tripwire: foco e posição usam refs por id, sem casar seletor com array', () => {
    const origem = fonte();

    expect(origem).toContain('registrar(entrada.id, no)');
    expect(origem).toContain('botoes.get(id)?.focus()');
    expect(origem).not.toContain('querySelectorAll');
    expect(origem).toContain('posicionarMenu(');
    expect(origem).toContain('position: fixed');
    expect(origem).toContain('overflow: auto');
  });

  it('tripwire: o menu vive na top layer por popover, sem z-index', () => {
    const origem = fonte();

    expect(origem).toContain('popover="auto"');
    expect(origem).toContain('showPopover()');
    expect(origem).toContain('ontoggle=');
    expect(origem).toContain('hidePopover()');
    expect(estilo()).not.toContain('z-index');
    expect(estilo()).toContain(':not(:popover-open)');
  });

  it('tripwire: posiciona antes de pintar e remede com ResizeObserver e visualViewport', () => {
    const origem = fonte();

    expect(estilo()).toContain('visibility: hidden');
    expect(origem).toContain('data-posicionado');
    expect((origem.match(/getBoundingClientRect/g) ?? [])).toHaveLength(1);
    expect(origem).toContain('new ResizeObserver(');
    expect(origem).toContain('visualViewport');
    expect(origem).toContain('offsetLeft');
    expect(origem).toContain('offsetTop');
    expect(origem).toContain("removeEventListener('resize'");
    expect(origem).toContain("removeEventListener('scroll'");
  });

  it('tripwire: o menu sempre tem saída, devolve o foco e fecha no focusin de fora', () => {
    const origem = fonte();

    expect(origem).toContain('aoFechar: () => void;');
    expect(origem).not.toContain('aoFechar?');
    expect(origem).toContain('focoAnterior');
    expect(origem).toContain('devolverFoco');
    expect(origem).toContain('onfocusin=');
    expect(origem).toContain('target');
  });

  it('tripwire: atalho usa text-secondary e a área de toque segue o token mobile', () => {
    const css = estilo();
    const atalho = css.slice(css.indexOf('.atalho'), css.indexOf('.separador'));

    expect(atalho).toContain('var(--tl-color-text-secondary)');
    expect(atalho).not.toContain('var(--tl-color-text-muted)');
    expect(css).toContain('@media (pointer: coarse)');
    expect(css).toContain('var(--tl-size-control-height-mobile)');
  });

  it('tripwire: separador é hr nativo, não div com papel artificial', () => {
    const origem = fonte();

    expect(origem).toContain('<hr class="separador" />');
    expect(origem).not.toContain('role="separator"');
  });
});
