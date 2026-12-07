import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import PainelFila, { comAcoesRicas } from './PainelFila.svelte';
import { FilaPainel, type ItemFila } from '../../lib/fila/filaPainel.svelte';
import type { LibraryHistoryEntry, QueueStatus, QueueView, TrackRef } from '../../lib/ipc/types';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'PainelFila.svelte'), 'utf8');
}

function estilo(): string {
  const origem = fonte();
  return origem.slice(origem.indexOf('<style>'));
}

function regra(css: string, seletor: string, desde = 0): string {
  const inicio = css.indexOf(`${seletor} {`, desde);
  const fim = css.indexOf('\n  }', inicio);
  return css.slice(inicio, fim + 4);
}

function corpoBalanceado(css: string, abertura: number): string {
  let profundidade = 0;
  for (let posicao = abertura; posicao < css.length; posicao += 1) {
    if (css[posicao] === '{') profundidade += 1;
    if (css[posicao] === '}') {
      profundidade -= 1;
      if (profundidade === 0) return css.slice(abertura + 1, posicao);
    }
  }
  return '';
}

function quadrosDasAnimacoes(css: string): string[] {
  return [...css.matchAll(/@keyframes\s+[\w-]+\s*\{/g)].map((achado) =>
    corpoBalanceado(css, achado.index + achado[0].length - 1),
  );
}

function propriedadesAnimadas(css: string): string[] {
  const propriedades = new Set<string>();
  for (const corpo of quadrosDasAnimacoes(css)) {
    for (const declaracao of corpo.matchAll(/([a-z-]+)\s*:/g)) propriedades.add(declaracao[1] ?? '');
  }
  return [...propriedades].sort();
}

function seletoresQueAnimam(css: string): string[] {
  return [...css.matchAll(/([^{}]+)\{[^{}]*\banimation(?:-name)?\s*:/g)].map((achado) =>
    (achado[1] ?? '').trim(),
  );
}

function propriedadesEmTransicao(css: string): string[] {
  const propriedades = new Set<string>();
  for (const transicao of css.matchAll(/transition\s*:([^;]+);/g)) {
    for (const segmento of (transicao[1] ?? '').split(',')) {
      propriedades.add(segmento.trim().split(/\s+/)[0] ?? '');
    }
  }
  return [...propriedades].sort();
}

const status: QueueStatus = {
  trackId: '',
  positionMs: 0,
  durationMs: 0,
  isPlaying: false,
  volume: null,
  volumeForced: null,
  muted: null,
  qualityRequested: null,
  volumeLocked: null,
  volumeLockReason: null,
  repeat: null,
  qualityLabel: null,
  qualityTier: null,
  mode: null,
  deviceId: null,
  fallback: null,
  source: null,
  error: null,
  buffering: null,
};

const view: QueueView = {
  trackIds: ['11', '12', '13', '14'],
  index: 1,
  shuffled: false,
  source: null,
  sourceTitle: 'Maré de Vidro',
  sourceKind: 'album',
  sourceItemType: 'album',
  sourceItemId: '20',
};

function item(id: string, titulo: string, duracaoMs: number): ItemFila {
  return {
    id,
    titulo,
    artista: 'Íris Cobalto',
    artistaId: '30',
    album: 'Maré de Vidro',
    albumId: '20',
    imagemId: 'alb/01',
    images: null,
    duracaoMs,
  };
}

const itens: ItemFila[] = [
  item('11', 'Fio de Luz', 252_000),
  item('12', 'Neblina', 266_000),
  item('13', 'Cobalto', 228_000),
  item('14', 'Horizonte', 194_000),
];

function painelAberto(indice = 1, faixas: ItemFila[] = itens): FilaPainel {
  const painel = new FilaPainel({
    fila: () => Promise.resolve(view),
    faixa: (id: string) => Promise.resolve({ trackId: id } as TrackRef),
    historico: () => Promise.resolve({ items: [], nextCursor: null }),
    tocarLista: () => Promise.resolve(status),
    tocarFaixa: () => Promise.resolve(status),
    definirFila: () => Promise.resolve(status),
    assinarFila: () => Promise.resolve(() => {}),
    assinarHistorico: () => Promise.resolve(() => {}),
  });
  painel.aberta = true;
  painel.indice = indice;
  painel.itens = faixas;
  painel.execucoes = faixas.slice(0, indice).map((faixa, playId): LibraryHistoryEntry => ({
    playId: playId + 1,
    trackId: faixa.id,
    title: faixa.titulo,
    artist: faixa.artista,
    album: faixa.album,
    albumId: faixa.albumId,
    imageId: faixa.imagemId,
    durationMs: faixa.duracaoMs,
    playedAt: playId + 1,
  }));
  painel.origem = {
    kind: 'album',
    titulo: 'Maré de Vidro',
    itemType: 'album',
    itemId: '20',
  };
  return painel;
}

describe('PainelFila', () => {
  it('abre como sobreposição fixa, sem diálogo modal, com cabeçalho, contagem e origem', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toMatch(/<aside[^>]*aria-label="Fila de reprodução"/);
    expect(body).not.toContain('role="dialog"');
    expect(body).not.toContain('aria-modal');
    expect(body).toContain('Fila');
    expect(body).toContain('4 faixas');
    expect(body).toContain('Tocando de');
    expect(body).toContain('Álbum · Maré de Vidro');
  });

  it('lista capa, título, artista e link do álbum com a faixa', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Neblina');
    expect(body).toContain('Íris Cobalto');
    expect(body).toContain('#/detail/20?tipo=album&amp;faixa=11');
    expect(body).toContain('Abrir álbum de Fio de Luz');
  });

  it('não mostra duração nem número de posição em nenhuma linha', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).not.toContain('4:12');
    expect(body).not.toContain('4:26');
    expect(body).not.toContain('class="duracao');
    expect(body).not.toContain('class="posicao');
    expect(body).not.toMatch(/>\s*0[1-4]\s*</);
  });

  it('marca só a posição atual e anuncia a faixa atual', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body.match(/aria-current="true"/g)).toHaveLength(1);
    expect(body).toContain('Tocando agora: Neblina');
    expect(body).toContain('aria-live="polite"');
  });

  it('põe o histórico acima da faixa atual e as próximas abaixo', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });
    const historico = body.indexOf('>Histórico<');
    const atual = body.indexOf('data-fila-atual');
    const proximas = body.indexOf('>A seguir<');

    expect(historico).toBeGreaterThan(-1);
    expect(body.indexOf('>Fio de Luz<')).toBeGreaterThan(historico);
    expect(body.indexOf('>Fio de Luz<')).toBeLessThan(atual);
    expect(atual).toBeGreaterThan(historico);
    expect(body.indexOf('>Neblina<')).toBeGreaterThan(atual);
    expect(proximas).toBeGreaterThan(body.indexOf('>Neblina<'));
    expect(body.indexOf('>Cobalto<')).toBeGreaterThan(proximas);
    expect(body.indexOf('>Horizonte<')).toBeGreaterThan(body.indexOf('>Cobalto<'));
  });

  it('sem faixa anterior não desenha a seção Histórico; sem próximas não desenha A seguir', () => {
    const primeira = render(PainelFila, { props: { fila: painelAberto(0) } }).body;
    const ultima = render(PainelFila, { props: { fila: painelAberto(3) } }).body;

    expect(primeira).not.toContain('>Histórico<');
    expect(primeira).toContain('>A seguir<');
    expect(ultima).toContain('>Histórico<');
    expect(ultima).not.toContain('>A seguir<');
  });

  it('cada linha troca a duração por um botão de ações com as reticências arredondadas', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toContain('aria-label="Mais ações para Fio de Luz"');
    expect(body).toContain('aria-label="Mais ações para Neblina"');
    expect(body).toContain('aria-label="Mais ações para Horizonte"');
    expect(body.match(/aria-haspopup="menu"/g)).toHaveLength(4);
    expect(body.match(/bx-dots-horizontal-rounded/g)).toHaveLength(4);
  });

  it('só as próximas são reordenáveis e anunciam o atalho de teclado', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body.match(/data-fila-proxima/g)).toHaveLength(2);
    expect(body.match(/aria-keyshortcuts="Alt\+ArrowUp Alt\+ArrowDown"/g)).toHaveLength(2);
    expect(body).toContain('Alt com seta para cima ou para baixo');
  });

  it('sem próximas não explica reordenação', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto(3) } });

    expect(body).not.toContain('data-fila-proxima');
    expect(body).not.toContain('Alt com seta');
  });

  it('anuncia o resultado de mover em região polida própria', () => {
    const painel = painelAberto();
    painel.aviso = 'Cobalto movida para a posição 2 de 2 em A seguir';

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).toMatch(/aria-live="polite"[^>]*>Cobalto movida para a posição 2 de 2 em A seguir</);
  });

  it('mostra Limpar fila com a lista e esconde Salvar como playlist', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toContain('Limpar fila');
    expect(body).not.toContain('Salvar como playlist');
  });

  it('fila vazia não mostra Limpar fila nem lista inventada', () => {
    const painel = painelAberto();
    painel.itens = [];
    painel.execucoes = [];
    painel.indice = 0;
    painel.origem = null;

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).toContain('Fila vazia');
    expect(body).not.toContain('Limpar fila');
    expect(body).not.toContain('<ol');
    expect(body).not.toContain('Tocando de');
    expect(body).not.toContain('>Histórico<');
    expect(body).not.toContain('>A seguir<');
  });

  it('confirmação explica a consequência, com cancelar e perigo', () => {
    const painel = painelAberto();
    painel.confirmandoLimpeza = true;

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).toContain('Limpar fila?');
    expect(body).toContain('Isto remove 4 faixas da fila. A reprodução para.');
    expect(body).toContain('A fila fica vazia e a reprodução para.');
    expect(body).toContain('Cancelar');
    expect(body).toContain('data-variante="perigo"');
    expect(body).toMatch(/<button[^>]*autofocus/);
  });

  it('fechado não desenha o painel', () => {
    const painel = painelAberto();
    painel.aberta = false;

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).not.toContain('<aside');
    expect(body).not.toContain('Limpar fila');
  });

  it('é aside ancorado: só ocupa a terceira coluna do grid enquanto aberto, na largura do token', () => {
    const css = estilo();
    const origem = fonte();
    const coluna = regra(css, '  .coluna');
    const base = regra(css, '  .fila');

    expect(origem.indexOf('{#if fila.aberta}')).toBeLessThan(origem.indexOf('<div class="coluna">'));
    expect(origem.indexOf('<div class="coluna">')).toBeLessThan(origem.indexOf('<aside'));
    expect(coluna).toContain('grid-column: 3');
    expect(coluna).toContain('grid-row: var(--fila-linha, 1)');
    expect(base).toContain('inline-size: var(--tl-size-queue-panel)');
    expect(base).not.toContain('position');
    expect(base).not.toContain('z-index');
    expect(base).not.toMatch(/\binset/);
  });

  it('o painel é um cartão solto na coluna, com borda, raio e elevação, como o do TIDAL', () => {
    const css = estilo();
    const base = regra(css, '  .fila');

    expect(base).toContain('border: var(--tl-size-hairline) solid var(--tl-color-border)');
    expect(base).toContain('border-radius: var(--tl-radius-lg)');
    expect(base).toContain('box-shadow: var(--tl-elevation-3)');
  });

  it('a fila sobe para a camada do diálogo, para ficar visível por cima de Tocando agora', () => {
    const coluna = regra(estilo(), '  .coluna');

    expect(coluna).toContain('z-index: var(--tl-z-dialog)');
    expect(regra(estilo(), '  .fila')).not.toContain('z-index');
  });

  it('a coluna recorta a entrada com overflow clip, para o painel fora da caixa não ser rolável', () => {
    const coluna = regra(estilo(), '  .coluna');

    expect(coluna).toContain('overflow: clip');
    expect(coluna).not.toMatch(/overflow(?:-[a-z]+)?:\s*(?:hidden|auto|scroll)/);
    expect(coluna).toContain('min-inline-size: 0');
    expect(coluna).toContain('grid-template-rows: minmax(0, 1fr)');
  });

  it('no macOS a coluna começa abaixo da faixa de arrasto, por variável da casca', () => {
    expect(regra(estilo(), '  .coluna')).toContain(
      'padding-block-start: var(--recuo-topo-fila, 0)',
    );
  });

  it('o aside não rola ancestral: a posição inicial rola só a área da própria fila', () => {
    const origem = fonte();

    expect(origem).not.toContain('scrollIntoView');
    expect(origem).toContain("from '../../lib/fila/posicionarFila'");
    expect(origem).toContain('rolarAreaParaOTopo(area, alvo)');
  });

  it('só abaixo de 64rem o aside vira sobreposição fixa, abaixo do reprodutor', () => {
    const css = estilo();
    const base = regra(css, '  .fila');
    const estreito = regra(css, '    .fila', css.indexOf('@media (width < 64rem)'));

    expect(base).not.toContain('fixed');
    expect(estreito).toContain('position: fixed');
    expect(estreito).toContain('inset-inline-end: var(--tl-space-lg)');
    expect(estreito).not.toContain('z-index');
    expect(estreito).toContain('var(--reprodutor-altura, var(--tl-size-player-bar))');
    expect(estreito).not.toMatch(/\bborder(?!-radius)/);
  });

  it('a coluna recua da borda da janela e termina acima do reprodutor flutuante', () => {
    const css = estilo();
    const ancorado = regra(css, '  .fila');
    const coluna = regra(css, '  .coluna');

    expect(coluna).toContain('padding-inline-end: var(--tl-space-sm)');
    expect(coluna).toContain('padding-block-end: var(--fila-recuo-inferior, var(--tl-space-sm))');
    expect(coluna).not.toContain('reprodutor-altura');
    expect(ancorado).not.toContain('margin-block-end');
    expect(ancorado).not.toContain('reprodutor-altura');
  });

  it('ao abrir, rola a seção da faixa atual para o topo da área de rolagem', () => {
    const origem = fonte();

    expect(origem).toContain('data-fila-rolagem');
    expect(origem).toContain('data-fila-atual');
    expect(origem).toContain('fila.aguardandoPosicionamento');
    expect(origem).toContain('fila.confirmarPosicionamento()');
    expect(origem).toContain("querySelector<HTMLElement>('[data-fila-rolagem]')");
    expect(origem).toContain("querySelector<HTMLElement>('[data-fila-atual]')");
  });

  it('carrega histórico mais antigo ao rolar para o topo, mantendo a posição visual', () => {
    const origem = fonte();

    expect(origem).toContain('onscroll={aoRolar}');
    expect(origem).toContain('fila.carregarMaisHistorico()');
    expect(origem).toContain('area.scrollHeight - alturaAnterior');
    expect(origem).toContain('fila.historicoTemMais');
  });

  it('o trecho da faixa atual e das próximas sempre enche a área, para a atual poder chegar ao topo', () => {
    const css = estilo();

    expect(regra(css, '  .conteudo')).toContain('container-type: size');
    expect(regra(css, '  .conteudo')).toContain('padding-block: var(--tl-space-none) var(--tl-space-sm)');
    expect(regra(css, '  .trecho-ativo')).toContain('min-block-size: 100cqb');
    expect(fonte()).toContain('<div class="trecho-ativo">');
  });

  it('arrasta por pointer events, só com mouse ou caneta, e não por HTML5 DnD', () => {
    const origem = fonte();

    expect(origem).toContain('onpointerdown');
    expect(origem).toContain('onpointermove');
    expect(origem).toContain('onpointerup');
    expect(origem).toContain('onpointercancel');
    expect(origem).toContain('setPointerCapture');
    expect(origem).toContain("evento.pointerType === 'touch'");
    expect(origem).toContain('draggable="false"');
    expect(origem).not.toContain('ondragstart');
    expect(origem).not.toContain('ondrop');
    expect(origem).not.toContain('draggable="true"');
  });

  it('reordena só pelo comando do core e recarrega o estado, sem cópia própria', () => {
    const origem = fonte();

    expect(origem).toContain('fila.mover(');
    expect(origem).toContain('fila.remover(');
    expect(origem).not.toContain('definirFila');
    expect(origem).not.toContain('queueSet');
    expect(origem).not.toContain('splice(');
  });

  it('cancela o arrasto com Esc e descarta a soltura se a faixa atual mudou', () => {
    const origem = fonte();

    expect(origem).toContain('cancelarArrasto()');
    expect(origem).toContain('fila.indice !== concluido.indiceAtual');
  });

  it('move pelo teclado com Alt+Seta e devolve o foco à linha movida', () => {
    const origem = fonte();

    expect(origem).toContain('evento.altKey');
    expect(origem).toContain("'ArrowUp'");
    expect(origem).toContain("'ArrowDown'");
    expect(origem).toContain("'Alt+ArrowUp Alt+ArrowDown'");
    expect(origem).toContain('data-fila-indice');
    expect(origem).toContain('focarLinha(');
  });

  it('mostra onde vai cair a faixa arrastada e só anima sem preferência por menos movimento', () => {
    const css = estilo();
    const semMovimento = css.indexOf('@media (prefers-reduced-motion: no-preference)');

    expect(css).toContain("[data-soltura='antes']");
    expect(css).toContain("[data-soltura='depois']");
    expect(css).toContain('background-color: var(--tl-color-accent)');
    expect(semMovimento).toBeGreaterThan(-1);
    expect(css.indexOf('transition')).toBeGreaterThan(semMovimento);
    expect(css.indexOf('animation:')).toBeGreaterThan(semMovimento);
  });

  it('a entrada anima só transform e opacity, nunca propriedade de layout', () => {
    const css = estilo();

    expect(propriedadesAnimadas(css)).toEqual(['opacity', 'transform']);
    expect(css).not.toMatch(/(?<![\w-])inline-size:\s*0(?![\w.])/);
  });

  it('a entrada desliza um passo da borda direita com fade', () => {
    const [quadros] = quadrosDasAnimacoes(estilo());

    expect(quadros).toContain('transform: translateX(var(--tl-space-xxl))');
    expect(quadros).toContain('opacity: 0');
  });

  it('largo e estreito compartilham uma só animação, em um só elemento', () => {
    const css = estilo();

    expect(quadrosDasAnimacoes(css)).toHaveLength(1);
    expect(css).not.toContain('abrir-fila-sobreposta');
    expect(seletoresQueAnimam(css)).toEqual(['.fila']);
  });

  it('a entrada só roda sem preferência por menos movimento', () => {
    const css = estilo();
    const semMovimento = css.indexOf('@media (prefers-reduced-motion: no-preference)');
    const usos = [...css.matchAll(/\banimation(?:-name)?\s*:/g)];

    expect(usos.length).toBeGreaterThan(0);
    for (const uso of usos) expect(uso.index).toBeGreaterThan(semMovimento);
  });

  it('sem blur, filtro nem will-change no painel, e as transições só tocam cor', () => {
    const css = estilo();

    expect(css).not.toMatch(/backdrop-filter|(?<![\w-])filter\s*:|will-change/);
    expect(propriedadesEmTransicao(css)).toEqual(['background-color', 'color']);
  });

  it('contém layout e estilo do painel e de cada linha, sem invalidar o shell', () => {
    const css = estilo();

    expect(regra(css, '  .fila')).toContain('contain: layout style');
    expect(regra(css, '  .item')).toContain('contain: layout style');
  });

  it('reaproveita o menu de contexto existente para as ações da faixa', () => {
    const origem = fonte();

    expect(origem).toContain("from '../comum/MenuContexto.svelte'");
    expect(origem).toContain('entradasDoMenu(');
    expect(origem).toContain('pedirNavegacao(');
    expect(origem).toContain('aria-haspopup="menu"');
    expect(origem).toContain('nome="reticencias-arredondadas"');
  });

  it('tripwire: sem html cru, sem modal e sem foco preso', () => {
    const origem = fonte();

    expect(origem).not.toContain('{@html}');
    expect(origem).not.toContain('Salvar como playlist');
    expect(origem).not.toContain('role="dialog"');
    expect(origem).not.toContain('aria-modal');
    expect(origem).not.toContain('prenderFoco');
    expect(origem).not.toContain('formatarDuracao');
    expect(origem).not.toContain('formatarNumero');
    expect(origem).toContain("from '../../lib/fila/filaPainelInstancia'");
    expect(origem).toContain('deveAlternarFila');
    expect(origem).toContain('focoDentroDoPainel');
    expect(origem).toContain('fila.painel-rotulo');
    expect(origem).toContain('var(--tl-size-queue-panel)');
    expect(origem).toContain('prefers-reduced-motion: no-preference');
  });
});

describe('PainelFila rica', () => {
  it('o rodapé oferece pular ocorrência e restaurar junto do limpar', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toContain('Limpar fila');
    expect(body).toContain('Pular ocorrência');
    expect(body).toContain('Restaurar');
  });

  it('pular e restaurar chamam o core e recarregam a fila, com erro próprio', () => {
    const origem = fonte();

    expect(origem).toContain('queueSkipOccurrence()');
    expect(origem).toContain('queueRestore()');
    expect(origem).toContain('fila.carregar()');
    expect(origem).toContain('fila.rica.erro');
  });

  it('bloquear/desbloquear artista chama o core com id e nome e recarrega', () => {
    const origem = fonte();

    expect(origem).toContain('queueBlockArtist(');
    expect(origem).toContain('queueUnblockArtist(');
    expect(origem).toContain('bloquear-artista');
    expect(origem).toContain('desbloquear-artista');
  });

  it('anexa não-tocar-este-artista ao menu da linha, com separador', () => {
    const base = [{ tipo: 'item', id: 'tocar', rotulo: 'Tocar' }] as const;
    const faixa = item('11', 'Fio de Luz', 252_000);

    const comBloqueio = comAcoesRicas([...base], faixa, false);
    const ultimo = comBloqueio.at(-1);

    expect(comBloqueio.map((entrada) => entrada.id)).toEqual([
      'tocar',
      'separador-fila-rica',
      'bloquear-artista',
    ]);
    expect(ultimo?.tipo).toBe('item');
    expect(comAcoesRicas([...base], faixa, true).at(-1)?.id).toBe('desbloquear-artista');
  });

  it('sem artistaId não anexa nada e sem base não separa', () => {
    const faixa = item('11', 'Fio de Luz', 252_000);
    const semArtista = { ...faixa, artistaId: null };
    const base = [{ tipo: 'item', id: 'tocar', rotulo: 'Tocar' }] as const;

    expect(comAcoesRicas([...base], semArtista, false)).toEqual([...base]);
    expect(comAcoesRicas([], faixa, false).map((entrada) => entrada.id)).toEqual([
      'bloquear-artista',
    ]);
  });
});
