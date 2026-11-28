<script lang="ts">
  import Icone from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  interface Propriedades {
    valor?: string;
    rotulo?: string | null;
    placeholder?: string | null;
    aoLimpar?: (() => void) | null;
  }

  let {
    valor = $bindable(''),
    rotulo = null,
    placeholder = null,
    aoLimpar = null,
  }: Propriedades = $props();

  const id = $props.id();
  const dicio = $derived(dicionarioAtivo());
  const rotuloVisivel = $derived(rotulo ?? t(dicio, 'ajustes.busca.rotulo'));
  const placeholderVisivel = $derived(placeholder ?? t(dicio, 'ajustes.busca.placeholder'));
  const limparRotulo = $derived(t(dicio, 'ajustes.busca.limpar'));

  let campo = $state<HTMLInputElement | null>(null);

  function limpar(): void {
    valor = '';
    aoLimpar?.();
    campo?.focus();
  }

  function tecla(evento: KeyboardEvent): void {
    if (evento.key !== 'Escape') return;
    if (valor === '') {
      campo?.blur();
      return;
    }
    evento.preventDefault();
    limpar();
  }

  function atalho(evento: KeyboardEvent): void {
    if (evento.key !== '/' || evento.ctrlKey || evento.metaKey || evento.altKey) return;
    const alvo = evento.target;
    if (
      alvo instanceof HTMLInputElement ||
      alvo instanceof HTMLTextAreaElement ||
      alvo instanceof HTMLSelectElement ||
      (alvo instanceof HTMLElement && alvo.isContentEditable)
    ) {
      return;
    }
    evento.preventDefault();
    campo?.focus();
  }
</script>

<svelte:window onkeydown={atalho} />

<div class="busca" role="search">
  <label class="rotulo" for={id}>{rotuloVisivel}</label>
  <div class="campo">
    <span class="glifo" aria-hidden="true"><Icone nome="buscar" tamanho="pequeno" /></span>
    <input
      class="entrada"
      id={id}
      type="search"
      placeholder={placeholderVisivel}
      bind:value={valor}
      bind:this={campo}
      autocomplete="off"
      spellcheck="false"
      onkeydown={tecla}
    />
    {#if valor !== ''}
      <button class="limpar" type="button" aria-label={limparRotulo} onclick={limpar}>
        <Icone nome="fechar" tamanho="pequeno" />
      </button>
    {/if}
  </div>
</div>

<style>
  .busca {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .rotulo {
    position: absolute;
    inline-size: var(--tl-size-hairline);
    block-size: var(--tl-size-hairline);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .campo {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-secondary);

    &:focus-within {
      border-color: var(--tl-color-focus);
      color: var(--tl-color-text-primary);
    }
  }

  .glifo {
    display: inline flex;
    color: var(--tl-color-text-secondary);
  }

  .entrada {
    min-inline-size: 0;
    border: 0;
    background: transparent;
    color: var(--tl-color-text-primary);
    font: inherit;
    outline: none;

    &::placeholder {
      color: var(--tl-color-text-secondary);
    }
  }

  .limpar {
    display: inline grid;
    place-items: center;
    padding: var(--tl-space-xxs);
    border: 0;
    border-radius: var(--tl-radius-sm);
    background: transparent;
    color: var(--tl-color-text-secondary);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  @media (pointer: coarse) {
    .campo {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }
</style>
