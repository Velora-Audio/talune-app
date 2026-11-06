<script lang="ts">
  import Icone from '../Icone.svelte';
  import { push } from 'svelte-spa-router';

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
    push('/search');
  }
</script>

<svelte:window onkeydown={focar} />

{#snippet atalho()}
  <kbd class="atalho" aria-hidden="true">/</kbd>
{/snippet}

{#snippet escopo()}
  <span class="escopo">Tudo</span>
{/snippet}

<form class="campo" role="search" onsubmit={irParaBusca}>
  <Icone nome="buscar" />
  <input
    id="campo-busca"
    class="entrada"
    type="search"
    placeholder="Buscar"
    aria-label="Buscar"
    autocomplete="off"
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
    border-inline-start: var(--tl-size-hairline) solid var(--tl-color-border);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: uppercase;
  }
</style>
