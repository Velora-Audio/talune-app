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
    if (tecla === 'Escape') return { tipo: 'fechar' };

    if (tecla === 'ArrowDown' || tecla === 'ArrowUp') {
      const id = vizinhoHabilitado(entradas, atual, tecla === 'ArrowDown' ? 1 : -1);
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
    aoFechar?: (() => void) | null;
  }

  let {
    rotulo,
    titulo,
    subtitulo = null,
    itens,
    x = 0,
    y = 0,
    aoAcionar,
    aoFechar = null,
  }: Propriedades = $props();

  const MARGEM_VISAO = 8;

  let raiz = $state<HTMLDivElement | null>(null);
  let ativo = $state<string | null>(null);
  let posicao = $state<PosicaoMenu | null>(null);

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

  function acionar(id: string | null) {
    if (id === null) return;
    aoAcionar(id);
    aoFechar?.();
  }

  function aoTeclar(evento: KeyboardEvent) {
    const acao = acaoDaTecla(evento.key, itens, ativo);
    if (!acao) return;

    evento.preventDefault();
    evento.stopPropagation();

    if (acao.tipo === 'fechar') {
      aoFechar?.();
      return;
    }

    if (acao.tipo === 'focar') {
      focar(acao.id);
      return;
    }

    acionar(acao.id);
  }

  function aoClicarFora(evento: MouseEvent) {
    if (!aoFechar) return;

    const alvo = evento.target instanceof Element ? evento.target : null;
    if (estaDentroDoMenu(alvo, raiz)) return;

    aoFechar();
  }

  function montar(no: HTMLDivElement) {
    raiz = no;

    untrack(() => {
      const caixa = no.getBoundingClientRect();
      const visao = globalThis.visualViewport;
      const tamanhoVisao = {
        largura: visao?.width ?? globalThis.innerWidth,
        altura: visao?.height ?? globalThis.innerHeight,
      };

      posicao = posicionarMenu({ x, y }, { largura: caixa.width, altura: caixa.height }, tamanhoVisao, MARGEM_VISAO);
      focar(primeiroHabilitado(itens));
    });

    return () => {
      raiz = null;
      botoes.clear();
    };
  }
</script>

<svelte:window onclick={aoClicarFora} />

<div
  class="menu"
  role="menu"
  aria-label={rotulo}
  tabindex={-1}
  data-menu-contexto
  style:inset-inline-start={posicao === null ? undefined : `${posicao.x}px`}
  style:inset-block-start={posicao === null ? undefined : `${posicao.y}px`}
  style:max-block-size={posicao === null ? undefined : `${posicao.alturaMaxima}px`}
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

  {#each itens as entrada (entrada.id)}
    {#if entrada.tipo === 'separador'}
      <div class="separador" role="separator"></div>
    {:else}
      <button
        type="button"
        class="item"
        role="menuitem"
        data-id={entrada.id}
        data-danger={entrada.perigo ? 'true' : undefined}
        disabled={entrada.desabilitado}
        aria-disabled={entrada.desabilitado ? 'true' : undefined}
        title={entrada.desabilitado ? (entrada.motivo ?? undefined) : undefined}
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
      </button>
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    display: block grid;
    inline-size: var(--tl-size-context-menu);
    max-block-size: 100dvb;
    overflow: auto;
    overscroll-behavior: contain;
    padding: var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-overlay);
    box-shadow: var(--tl-elevation-3);
    z-index: var(--tl-z-overlay);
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
    color: var(--tl-color-text-muted);
  }

  .separador {
    block-size: var(--tl-size-hairline);
    margin-block: var(--tl-space-xs);
    background-color: var(--tl-color-border);
  }

  @media (prefers-reduced-motion: no-preference) {
    .item {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
