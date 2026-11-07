<script module lang="ts">
  export interface ItemFaixa {
    id: string;
    titulo: string;
    artista?: string | null;
    duracaoMs?: number | null;
    numero?: number | null;
  }

  export function formatarNumero(numero: number | null | undefined): string | null {
    if (typeof numero !== 'number' || !Number.isFinite(numero)) return null;
    const inteiro = Math.trunc(numero);
    if (inteiro < 1) return null;
    return String(inteiro).padStart(2, '0');
  }

  export function formatarDuracao(duracaoMs: number | null | undefined): string | null {
    if (typeof duracaoMs !== 'number' || !Number.isFinite(duracaoMs)) return null;
    const segundos = Math.round(duracaoMs / 1000);
    if (segundos < 1) return null;
    const minutos = Math.floor(segundos / 60);
    return `${minutos}:${String(segundos % 60).padStart(2, '0')}`;
  }
</script>

<script lang="ts">
  import Icone from '../Icone.svelte';

  interface Propriedades {
    id: string;
    titulo: string;
    numero?: number | null;
    artista?: string | null;
    duracaoMs?: number | null;
    tocando?: boolean;
    aoTocar: (id: string) => void;
    aoAbrirMenu?: ((id: string) => void) | null;
  }

  let {
    id,
    titulo,
    numero = null,
    artista = null,
    duracaoMs = null,
    tocando = false,
    aoTocar,
    aoAbrirMenu = null,
  }: Propriedades = $props();

  let numeroTexto = $derived(formatarNumero(numero));
  let artistaTexto = $derived(artista?.trim() ?? '');
  let duracaoTexto = $derived(formatarDuracao(duracaoMs));
  let temMenu = $derived(aoAbrirMenu !== null);
</script>

<div class="linha-faixa" data-tocando={tocando ? '' : undefined}>
  <button
    type="button"
    class="tocar"
    aria-current={tocando ? 'true' : undefined}
    onclick={() => aoTocar(id)}
  >
    <span class="numero" aria-hidden="true">{numeroTexto ?? ''}</span>
    <span class="texto">
      <span class="titulo">{titulo}</span>
      {#if artistaTexto !== ''}
        <span class="artista">{artistaTexto}</span>
      {/if}
    </span>
    {#if duracaoTexto !== null}
      <span class="duracao">{duracaoTexto}</span>
    {/if}
  </button>

  {#if temMenu}
    <button
      type="button"
      class="menu"
      aria-label={`Mais ações para ${titulo}`}
      onclick={() => aoAbrirMenu?.(id)}
    >
      <Icone nome="reticencias" />
    </button>
  {/if}
</div>

<style>
  .linha-faixa {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[data-tocando] {
      background: var(--tl-color-accent-tint);
      color: var(--tl-color-text-primary);

      .numero {
        color: var(--tl-color-accent);
      }
    }
  }

  .tocar {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--tl-size-track-row);
    border-radius: var(--tl-radius-md);
    text-align: start;
    color: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .numero {
    display: block grid;
    place-items: center;
    min-inline-size: calc(var(--tl-space-lg) + var(--tl-space-xs));
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    overflow: hidden;
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .artista {
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .duracao {
    justify-self: end;
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .menu {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  @media (pointer: coarse) {
    .tocar {
      min-block-size: var(--tl-size-list-row-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .linha-faixa,
    .menu {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
