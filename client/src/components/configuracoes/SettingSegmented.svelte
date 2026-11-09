<script lang="ts">
  export interface OpcaoSegmentada {
    valor: string;
    rotulo: string;
    descricao?: string | null;
  }

  interface Propriedades {
    rotulo: string;
    opcoes: readonly OpcaoSegmentada[];
    valor: string | null;
    desabilitado?: boolean;
    aoEscolher: (valor: string) => void | Promise<void>;
  }

  let {
    rotulo,
    opcoes,
    valor,
    desabilitado = false,
    aoEscolher,
  }: Propriedades = $props();

  const id = $props.id();

  function idDaOpcao(valorOpcao: string): string {
    return `${id}-${valorOpcao}`;
  }

  function focar(indice: number): void {
    const alvo = opcoes[indice];
    if (!alvo || typeof document === 'undefined') return;
    document.getElementById(idDaOpcao(alvo.valor))?.focus();
  }

  function escolher(escolhido: string): void {
    void aoEscolher(escolhido);
  }

  function navegar(evento: KeyboardEvent, indice: number): void {
    const ultimo = opcoes.length - 1;
    let alvo = indice;
    if (evento.key === 'ArrowRight' || evento.key === 'ArrowDown') alvo = indice === ultimo ? 0 : indice + 1;
    else if (evento.key === 'ArrowLeft' || evento.key === 'ArrowUp') alvo = indice === 0 ? ultimo : indice - 1;
    else if (evento.key === 'Home') alvo = 0;
    else if (evento.key === 'End') alvo = ultimo;
    else return;

    evento.preventDefault();
    const opcao = opcoes[alvo];
    if (!opcao) return;
    escolher(opcao.valor);
    focar(alvo);
  }
</script>

<div class="segmentado" role="radiogroup" aria-labelledby={`${id}-rotulo`}>
  <span class="rotulo" id={`${id}-rotulo`}>{rotulo}</span>

  <div class="opcoes">
    {#each opcoes as opcao, indice (opcao.valor)}
      <button
        id={idDaOpcao(opcao.valor)}
        class="opcao"
        type="button"
        role="radio"
        aria-checked={valor === opcao.valor}
        tabindex={valor === opcao.valor ? 0 : -1}
        disabled={desabilitado}
        onclick={() => escolher(opcao.valor)}
        onkeydown={(evento) => navegar(evento, indice)}
      >
        <span class="opcao-rotulo">{opcao.rotulo}</span>
        {#if opcao.descricao}
          <span class="opcao-descricao">{opcao.descricao}</span>
        {/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .segmentado {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .rotulo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
  }

  .opcoes {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-xs);
  }

  .opcao {
    display: block grid;
    gap: var(--tl-space-xxs);
    max-inline-size: 30ch;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font: inherit;
    text-align: start;

    &:hover:not(:disabled) {
      background-color: var(--tl-color-surface-overlay);
    }

    &[aria-checked='true'] {
      border-color: var(--tl-color-accent);
      background-color: var(--tl-color-accent-tint);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .opcao-rotulo {
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
  }

  .opcao-descricao {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  @media (pointer: coarse) {
    .opcao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }
</style>
