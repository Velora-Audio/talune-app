<script module lang="ts">
  import type { NomeGlifo } from '../Icone.svelte';

  export interface SeparadorMenu {
    tipo: 'separador';
    id: string;
  }

  export interface ItemMenu {
    tipo: 'item';
    id: string;
    rotulo: string;
    atalho?: string | null;
    perigo?: boolean;
    desabilitado?: boolean;
    motivo?: string | null;
    icone?: NomeGlifo | null;
    selecionado?: boolean;
  }

  export type EntradaMenu = ItemMenu | SeparadorMenu;

  export type AcaoMenu =
    | { tipo: 'focar'; id: string }
    | { tipo: 'acionar'; id: string }
    | { tipo: 'fechar' };

  export interface AncoraMenu {
    x: number;
    y: number;
  }

  export interface TamanhoCaixa {
    largura: number;
    altura: number;
  }

  export interface PosicaoMenu {
    x: number;
    y: number;
    alturaMaxima: number;
  }

  export function apenasItens(entradas: readonly EntradaMenu[]): ItemMenu[] {
    return entradas.filter((entrada): entrada is ItemMenu => entrada.tipo === 'item');
  }

  export function primeiroHabilitado(entradas: readonly EntradaMenu[]): string | null {
    return apenasItens(entradas).find((item) => !item.desabilitado)?.id ?? null;
  }

  export function ultimoHabilitado(entradas: readonly EntradaMenu[]): string | null {
    const itens = apenasItens(entradas);

    for (let indice = itens.length - 1; indice >= 0; indice -= 1) {
      const item = itens[indice];
      if (item && !item.desabilitado) return item.id;
    }

    return null;
  }

  export function vizinhoHabilitado(
    entradas: readonly EntradaMenu[],
    de: string | null,
    passo: 1 | -1,
  ): string | null {
    const itens = apenasItens(entradas);
    const total = itens.length;
    if (total === 0) return null;

    const posicao = de === null ? -1 : itens.findIndex((item) => item.id === de);
    let indice = posicao < 0 ? (passo > 0 ? -1 : 0) : posicao;

    for (let tentativa = 0; tentativa < total; tentativa += 1) {
      indice = (indice + passo + total) % total;
      const candidato = itens[indice];
      if (candidato && !candidato.desabilitado) return candidato.id;
    }

    return null;
  }

  export function acaoDaTecla(
    tecla: string,
    entradas: readonly EntradaMenu[],
    atual: string | null,
  ): AcaoMenu | null {
    if (tecla === 'Escape' || tecla === 'Tab') return { tipo: 'fechar' };

    if (tecla === 'ArrowDown' || tecla === 'ArrowUp') {
      const id = vizinhoHabilitado(entradas, atual, tecla === 'ArrowDown' ? 1 : -1);
      return id === null ? null : { tipo: 'focar', id };
    }

    if (tecla === 'Home' || tecla === 'End') {
      const id = tecla === 'Home' ? primeiroHabilitado(entradas) : ultimoHabilitado(entradas);
      return id === null ? null : { tipo: 'focar', id };
    }

    if (tecla === 'Enter') {
      const item = apenasItens(entradas).find((candidato) => candidato.id === atual);
      return item && !item.desabilitado ? { tipo: 'acionar', id: item.id } : null;
    }

    return null;
  }

  export function estaDentroDoMenu(alvo: Element | null, raiz: Element | null): boolean {
    if (!alvo || !raiz) return false;
    return alvo.closest('[data-menu-contexto]') === raiz;
  }

  export function posicionarMenu(
    ancora: AncoraMenu,
    tamanho: TamanhoCaixa,
    visao: TamanhoCaixa,
    margem: number,
  ): PosicaoMenu {
    const limiteX = Math.max(visao.largura - tamanho.largura - margem, margem);
    const limiteY = Math.max(visao.altura - tamanho.altura - margem, margem);

    const horizontal = ancora.x + tamanho.largura > visao.largura - margem
      ? ancora.x - tamanho.largura
      : ancora.x;
    const vertical = ancora.y + tamanho.altura > visao.altura - margem
      ? ancora.y - tamanho.altura
      : ancora.y;

    const x = Math.min(Math.max(horizontal, margem), limiteX);
    const y = Math.min(Math.max(vertical, margem), limiteY);

    return { x, y, alturaMaxima: Math.max(visao.altura - y - margem, margem) };
  }
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import Icone from '../Icone.svelte';

  interface Propriedades {
    rotulo: string;
    titulo: string;
    subtitulo?: string | null;
    itens: EntradaMenu[];
    x?: number;
    y?: number;
    aoAcionar: (id: string) => void;
    aoFechar: () => void;
  }

  let {
    rotulo,
    titulo,
    subtitulo = null,
    itens,
    x = 0,
    y = 0,
    aoAcionar,
    aoFechar,
  }: Propriedades = $props();

  const baseId = $props.id();
  const MARGEM_VISAO = 8;

  let raiz = $state<HTMLDivElement | null>(null);
  let ativo = $state<string | null>(null);
  let posicao = $state<PosicaoMenu | null>(null);
  let focoAnterior: HTMLElement | null = null;
  let fechando = false;

  const botoes = new Map<string, HTMLButtonElement>();

  function registrar(id: string, no: HTMLButtonElement) {
    botoes.set(id, no);

    return () => {
      botoes.delete(id);
    };
  }

  function focar(id: string | null) {
    if (id === null) return;
    ativo = id;
    botoes.get(id)?.focus();
  }

  function fechar() {
    if (fechando) return;
    fechando = true;
    aoFechar();
  }

  function acionar(id: string | null) {
    if (id === null) return;
    aoAcionar(id);
    fechar();
  }

  function aoTeclar(evento: KeyboardEvent) {
    const acao = acaoDaTecla(evento.key, itens, ativo);
    if (!acao) return;

    if (evento.key === 'Tab') {
      fechar();
      return;
    }

    evento.preventDefault();
    evento.stopPropagation();

    if (acao.tipo === 'fechar') {
      fechar();
      return;
    }

    if (acao.tipo === 'focar') {
      focar(acao.id);
      return;
    }

    acionar(acao.id);
  }

  function aoClicarFora(evento: MouseEvent) {
    const alvo = evento.target instanceof Element ? evento.target : null;
    if (estaDentroDoMenu(alvo, raiz)) return;

    fechar();
  }

  function aoFocarFora(evento: FocusEvent) {
    const alvo = evento.target;
    if (alvo instanceof Node && raiz?.contains(alvo)) return;

    fechar();
  }

  function aoAlternar(evento: Event) {
    if ('newState' in evento && evento.newState === 'closed') fechar();
  }

  function posicionar(no: HTMLDivElement) {
    const visao = globalThis.visualViewport;
    const deslocamento = {
      x: visao?.offsetLeft ?? 0,
      y: visao?.offsetTop ?? 0,
    };
    const tamanhoVisao = {
      largura: visao?.width ?? globalThis.innerWidth,
      altura: visao?.height ?? globalThis.innerHeight,
    };

    const limiteSalvo = no.style.maxBlockSize;
    no.style.maxBlockSize = 'none';
    const caixa = no.getBoundingClientRect();
    no.style.maxBlockSize = limiteSalvo;

    const proxima = posicionarMenu(
      { x: x + deslocamento.x, y: y + deslocamento.y },
      { largura: caixa.width, altura: caixa.height },
      tamanhoVisao,
      MARGEM_VISAO,
    );

    if (
      posicao === null ||
      posicao.x !== proxima.x ||
      posicao.y !== proxima.y ||
      posicao.alturaMaxima !== proxima.alturaMaxima
    ) {
      posicao = proxima;
    }
  }

  function devolverFoco() {
    const alvo = focoAnterior;
    focoAnterior = null;
    if (!alvo?.isConnected) return;

    const atual = document.activeElement;
    if (atual === null || atual === document.body || raiz?.contains(atual)) alvo.focus();
  }

  function montar(no: HTMLDivElement) {
    raiz = no;
    focoAnterior = document.activeElement instanceof HTMLElement ? document.activeElement : null;

    untrack(() => {
      if (typeof no.showPopover === 'function' && !no.matches(':popover-open')) no.showPopover();
      posicionar(no);
      focar(primeiroHabilitado(itens));
    });

    const aoMudarVisao = () => {
      const atual = raiz;
      if (atual) posicionar(atual);
    };

    const observador = new ResizeObserver(aoMudarVisao);
    observador.observe(no);
    globalThis.addEventListener('resize', aoMudarVisao);
    globalThis.visualViewport?.addEventListener('resize', aoMudarVisao);
    globalThis.visualViewport?.addEventListener('scroll', aoMudarVisao);

    return () => {
      fechando = true;
      observador.disconnect();
      globalThis.removeEventListener('resize', aoMudarVisao);
      globalThis.visualViewport?.removeEventListener('resize', aoMudarVisao);
      globalThis.visualViewport?.removeEventListener('scroll', aoMudarVisao);
      devolverFoco();
      if (no.isConnected && no.matches(':popover-open')) no.hidePopover();
      raiz = null;
      botoes.clear();
    };
  }
</script>

<svelte:window onclick={aoClicarFora} onfocusin={aoFocarFora} />

<div
  class="menu"
  role="menu"
  aria-label={rotulo}
  tabindex={-1}
  popover="auto"
  data-menu-contexto
  data-posicionado={posicao === null ? undefined : 'true'}
  style:inset-inline-start={posicao === null ? undefined : `${posicao.x}px`}
  style:inset-block-start={posicao === null ? undefined : `${posicao.y}px`}
  style:max-block-size={posicao === null ? undefined : `${posicao.alturaMaxima}px`}
  ontoggle={aoAlternar}
  onkeydown={aoTeclar}
  {@attach montar}
>
  <div class="cabecalho">
    <span class="capa" aria-hidden="true"></span>
    <div class="texto">
      <p class="titulo">{titulo}</p>
      {#if subtitulo}
        <p class="subtitulo">{subtitulo}</p>
      {/if}
    </div>
  </div>

  {#each itens as entrada, indice (entrada.id)}
    {#if entrada.tipo === 'separador'}
      <hr class="separador" />
    {:else}
      {@const motivo = entrada.motivo?.trim() ?? ''}
      {@const motivoVisivel = entrada.desabilitado === true && motivo.length > 0}
      {@const motivoId = `${baseId}-motivo-${indice}`}
      <button
        type="button"
        class="item"
        role={entrada.selecionado === undefined ? 'menuitem' : 'menuitemradio'}
        aria-checked={entrada.selecionado === undefined ? undefined : entrada.selecionado}
        data-id={entrada.id}
        data-danger={entrada.perigo ? 'true' : undefined}
        disabled={entrada.desabilitado}
        aria-disabled={entrada.desabilitado ? 'true' : undefined}
        aria-describedby={motivoVisivel ? motivoId : undefined}
        title={motivoVisivel ? motivo : undefined}
        onclick={() => acionar(entrada.id)}
        onfocus={() => {
          ativo = entrada.id;
        }}
        {@attach (no) => registrar(entrada.id, no)}
      >
        {#if entrada.icone}
          <Icone nome={entrada.icone} />
        {/if}
        <span class="rotulo">{entrada.rotulo}</span>
        {#if entrada.atalho}
          <span class="atalho">{entrada.atalho}</span>
        {/if}
        {#if entrada.selecionado}
          <span class="marca" aria-hidden="true"><Icone nome="confirmado" tamanho="pequeno" /></span>
        {/if}
      </button>
      {#if motivoVisivel}
        <span class="tl-visualmente-oculto" id={motivoId}>{motivo}</span>
      {/if}
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    inset: auto;
    margin: 0;
    display: block grid;
    inline-size: var(--tl-size-context-menu);
    max-block-size: 100dvb;
    overflow: auto;
    overscroll-behavior: contain;
    padding: var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-overlay);
    color: var(--tl-color-text-primary);
    box-shadow: var(--tl-elevation-3);
  }

  .menu:not(:popover-open) {
    display: none;
  }

  .menu:not([data-posicionado]) {
    visibility: hidden;
  }

  .cabecalho {
    display: block grid;
    grid-template-columns: var(--tl-size-cover-row) minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-sm);
    padding: var(--tl-space-sm);
    margin-block-end: var(--tl-space-xs);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .capa {
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    border-radius: var(--tl-radius-art);
    background:
      radial-gradient(
        70% 55% at 74% 18%,
        color-mix(in oklab, var(--tl-color-accent), var(--tl-color-text-primary) 10%) 0%,
        transparent 66%
      ),
      linear-gradient(
        158deg,
        color-mix(in oklab, var(--tl-color-accent), var(--tl-color-background) 58%),
        color-mix(in oklab, var(--tl-color-surface-raised), var(--tl-color-accent) 18%)
      );
  }

  .texto {
    min-inline-size: 0;
  }

  .titulo,
  .subtitulo {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .titulo {
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .subtitulo {
    font-size: var(--tl-type-caption-size);
    color: var(--tl-color-text-secondary);
  }

  .item {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-sm);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-align: start;

    &:hover:not(:disabled),
    &:focus-visible {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:disabled {
      color: var(--tl-color-text-muted);
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }

    &[data-danger='true'] {
      color: var(--tl-color-danger);
    }
  }

  .rotulo {
    min-inline-size: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .atalho {
    margin-inline-start: auto;
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    color: var(--tl-color-text-secondary);
  }

  .marca {
    display: block grid;
    place-items: center;
    margin-inline-start: auto;
    color: var(--tl-color-accent);
  }

  .separador {
    border: 0;
    margin: 0;
    margin-block: var(--tl-space-xs);
    block-size: var(--tl-size-hairline);
    background-color: var(--tl-color-border);
  }

  @media (pointer: coarse) {
    .item {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .item {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
