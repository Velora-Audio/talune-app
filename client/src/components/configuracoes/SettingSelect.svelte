<script lang="ts">
  export interface OpcaoSelect {
    valor: string;
    rotulo: string;
  }

  interface Propriedades {
    rotulo: string;
    descricao?: string | null;
    opcoes: readonly OpcaoSelect[];
    valor: string | null;
    desabilitado?: boolean;
    aoEscolher: (valor: string) => void | Promise<void>;
  }

  let {
    rotulo,
    descricao = null,
    opcoes,
    valor,
    desabilitado = false,
    aoEscolher,
  }: Propriedades = $props();

  const id = $props.id();
  const descricaoId = $derived(descricao ? `${id}-descricao` : undefined);

  function trocar(evento: Event): void {
    const alvo = evento.currentTarget as HTMLSelectElement;
    void aoEscolher(alvo.value);
  }
</script>

<div class="campo">
  <label class="rotulo" for={id}>{rotulo}</label>
  {#if descricao}
    <p class="descricao" id={descricaoId}>{descricao}</p>
  {/if}
  <select
    class="escolha"
    id={id}
    value={valor ?? ''}
    aria-describedby={descricaoId}
    disabled={desabilitado}
    onchange={trocar}
  >
    {#if valor === null}
      <option value="" disabled>Escolha uma opção</option>
    {/if}
    {#each opcoes as opcao (opcao.valor)}
      <option value={opcao.valor}>{opcao.rotulo}</option>
    {/each}
  </select>
</div>

<style>
  .campo {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .rotulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
  }

  .descricao {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .escolha {
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }

  @media (pointer: coarse) {
    .escolha {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }
</style>
