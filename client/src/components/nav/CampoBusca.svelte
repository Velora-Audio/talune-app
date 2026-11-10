<script lang="ts">
  import Icone from '../Icone.svelte';
  import { push, router } from 'svelte-spa-router';
  import {
    alternarEscopo,
    estadoEscopoBusca,
    proximoEscopo,
    rotuloDoEscopo,
  } from '../../lib/busca/escopoBusca.svelte';

  const termo = $derived(new URLSearchParams(router.querystring ?? '').get('q') ?? '');

  let focado = $state(false);
  let rascunho = $state('');
  const texto = $derived(focado ? rascunho : termo);
  const escopoAtual = $derived(estadoEscopoBusca.atual);
  const rotuloEscopo = $derived(rotuloDoEscopo(escopoAtual));
  const dicaEscopo = $derived(
    `Escopo da busca: ${rotuloEscopo}. Mudar para ${rotuloDoEscopo(proximoEscopo(escopoAtual))}`,
  );

  function destinoBusca(texto: string): string {
    const limpo = texto.trim();
    return limpo === '' ? '/search' : `/search?q=${encodeURIComponent(limpo)}`;
  }

  function focar(evento: KeyboardEvent): void {
    if (evento.key !== '/' || evento.metaKey || evento.ctrlKey || evento.altKey) return;
    const alvo = evento.target;
    if (
      alvo instanceof HTMLElement &&
      alvo.closest('input, textarea, select, [contenteditable="true"]')
    ) {
      return;
    }
    evento.preventDefault();
    document.getElementById('campo-busca')?.focus();
  }

  function irParaBusca(evento: SubmitEvent): void {
    evento.preventDefault();
    void push(destinoBusca(texto));
  }

  function digitar(evento: Event): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLInputElement)) return;
    rascunho = alvo.value;
  }

  function aoFocar(): void {
    if (focado) return;
    rascunho = termo;
    focado = true;
  }

  function aoDesfocar(): void {
    focado = false;
  }
</script>

<svelte:window onkeydown={focar} />

{#snippet atalho()}
  <kbd class="atalho" aria-hidden="true">/</kbd>
{/snippet}

{#snippet escopo()}
  <button
    type="button"
    class="escopo"
    aria-label={dicaEscopo}
    title={dicaEscopo}
    onclick={alternarEscopo}
  >{rotuloEscopo}</button>
{/snippet}

<form class="campo" role="search" onsubmit={irParaBusca}>
  <Icone nome="buscar" />
  <input
    id="campo-busca"
    data-focus-key="busca-campo"
    class="entrada"
    type="search"
    placeholder="Buscar"
    aria-label="Buscar"
    autocomplete="off"
    value={texto}
    oninput={digitar}
    onfocus={aoFocar}
    onblur={aoDesfocar}
  />
  {@render atalho()}
  {@render escopo()}
</form>

<style>
  .campo {
    container: campo-busca / inline-size;
    display: block grid;
    grid-template-columns: calc(var(--tl-space-lg) + var(--tl-space-xxs)) minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    inline-size: 20rem; /* token-pendente: largura do campo de busca, pedir token ao talune-design */
    max-inline-size: 100%;
    min-block-size: var(--tl-size-explore-chip);
    block-size: var(--tl-size-explore-chip);
    box-sizing: border-box;
    padding-inline: var(--tl-space-md) var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background: color-mix(in oklab, var(--tl-color-surface) 84%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-2);
    color: var(--tl-color-text-muted);
    transition:
      border-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
      background-color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:focus-within {
      border-color: var(--tl-color-focus);
      color: var(--tl-color-text-primary);
    }
  }

  .entrada {
    min-inline-size: 0;
    border: 0;
    background: transparent;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    outline: none;

    &::placeholder {
      color: var(--tl-color-text-secondary);
    }
  }

  .atalho,
  .escopo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .atalho {
    padding-inline: var(--tl-space-xs);
    padding-block: var(--tl-size-hairline);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-sm);
    font-family: var(--tl-font-mono);
  }

  .escopo {
    padding-inline: var(--tl-space-sm) var(--tl-space-xs);
    border-block: 0;
    border-inline-end: 0;
    border-inline-start: var(--tl-size-hairline) solid var(--tl-color-border);
    background: transparent;
    font: inherit;
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: uppercase;
    cursor: pointer;

    &:hover {
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }
</style>
