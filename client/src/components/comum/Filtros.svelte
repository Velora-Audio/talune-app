<script module lang="ts">
  export interface Filtro {
    id: string;
    rotulo: string;
    ativo: boolean;
  }

  export interface Ordenacao {
    id: string;
    rotulo: string;
  }
</script>

<script lang="ts">
  interface Propriedades {
    filtros: Filtro[];
    aoAlternar: (id: string) => void;
    ordenacoes?: Ordenacao[] | null;
    ordemAtual?: string | null;
    aoOrdenar?: ((id: string) => void) | null;
  }

  let {
    filtros,
    aoAlternar,
    ordenacoes = null,
    ordemAtual = null,
    aoOrdenar = null,
  }: Propriedades = $props();

  let temOrdem = $derived((ordenacoes?.length ?? 0) > 0 && aoOrdenar !== null);

  function escolherOrdem(evento: Event): void {
    const elemento = evento.currentTarget;
    if (!(elemento instanceof HTMLSelectElement)) return;
    aoOrdenar?.(elemento.value);
  }
</script>

<div class="filtros" role="group" aria-label="Filtros">
  <ul class="chips">
    {#each filtros as filtro (filtro.id)}
      <li>
        <button
          type="button"
          class="chip"
          aria-pressed={filtro.ativo ? 'true' : 'false'}
          onclick={() => aoAlternar(filtro.id)}
        >
          {filtro.rotulo}
        </button>
      </li>
    {/each}
  </ul>

  {#if temOrdem}
    <label class="ordem">
      <span class="ordem-rotulo">Ordem</span>
      <select class="ordem-selecao" value={ordemAtual ?? ''} onchange={escolherOrdem}>
        {#each ordenacoes ?? [] as opcao (opcao.id)}
          <option value={opcao.id}>{opcao.rotulo}</option>
        {/each}
      </select>
    </label>
  {/if}
</div>

<style>
  .filtros {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .chips {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .chip {
    display: inline flex;
    align-items: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    white-space: nowrap;

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-pressed='true'] {
      border-color: color-mix(in oklab, var(--tl-color-accent) 50%, var(--tl-color-border));
      background: var(--tl-color-accent-tint);
      color: var(--tl-color-accent);
    }

    &[aria-pressed='true']:hover {
      color: var(--tl-color-accent);
    }
  }

  .ordem {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    margin-inline-start: auto;
    min-inline-size: 0;
  }

  .ordem-rotulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .ordem-selecao {
    min-block-size: var(--tl-size-control-height-desktop);
    max-inline-size: 100%;
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
  }

  @media (pointer: coarse) {
    .chip,
    .ordem-selecao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .chip {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        border-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
