<script lang="ts">
  interface Propriedades {
    rotulo: string;
    descricao?: string | null;
    marcado: boolean | null;
    enviando?: boolean;
    desabilitado?: boolean;
    aoAlternar: (ligado: boolean) => boolean | void | Promise<boolean | void>;
  }

  let {
    rotulo,
    descricao = null,
    marcado,
    enviando = false,
    desabilitado = false,
    aoAlternar,
  }: Propriedades = $props();

  const id = $props.id();

  let otimista = $state<boolean | null>(null);
  let enviandoInterno = $state(false);

  const ligado = $derived(otimista ?? (marcado === true));
  const indisponivel = $derived(marcado === null);
  const ocupado = $derived(enviando || enviandoInterno);
  const descricaoId = $derived(descricao ? `${id}-descricao` : undefined);

  async function alternar(): Promise<void> {
    if (indisponivel || ocupado || desabilitado) return;
    const desejado = !ligado;
    otimista = desejado;
    enviandoInterno = true;
    try {
      const aceito = await aoAlternar(desejado);
      otimista = aceito === false ? null : desejado;
    } catch {
      otimista = null;
    } finally {
      enviandoInterno = false;
    }
  }
</script>

<div class="opcao" role="group" aria-labelledby={`${id}-rotulo`}>
  <button
    class="interruptor"
    type="button"
    role="switch"
    aria-checked={ligado}
    aria-busy={ocupado}
    aria-labelledby={`${id}-rotulo`}
    aria-describedby={descricaoId}
    disabled={indisponivel || desabilitado || ocupado}
    onclick={() => void alternar()}
  >
    <span class="trilho" aria-hidden="true">
      <span class="botao"></span>
    </span>
    <span class="rotulo" id={`${id}-rotulo`}>{rotulo}</span>
  </button>

  {#if descricao}
    <p class="descricao" id={descricaoId}>{descricao}</p>
  {/if}
</div>

<style>
  .opcao {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .interruptor {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-control-height-desktop);
    padding: 0;
    color: var(--tl-color-text-primary);
    font: inherit;
    text-align: start;

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
      border-radius: var(--tl-radius-pill);
    }
  }

  .trilho {
    position: relative;
    display: block flow;
    flex: none;
    inline-size: calc(var(--tl-space-xl) + var(--tl-space-md));
    block-size: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
  }

  .botao {
    position: absolute;
    inset-block-start: var(--tl-space-xxs);
    inset-inline-start: var(--tl-space-xxs);
    display: block flow;
    inline-size: var(--tl-space-md);
    block-size: var(--tl-space-md);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-text-secondary);
  }

  .interruptor[aria-checked='true'] .trilho {
    border-color: var(--tl-color-accent);
    background-color: var(--tl-color-accent-tint);
  }

  .interruptor[aria-checked='true'] .botao {
    background-color: var(--tl-color-accent);
    transform: translateX(calc(var(--tl-space-md) + var(--tl-space-xxs)));
  }

  .rotulo {
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .descricao {
    max-inline-size: 60ch;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  @media (pointer: coarse) {
    .interruptor {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao {
      transition: transform var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
