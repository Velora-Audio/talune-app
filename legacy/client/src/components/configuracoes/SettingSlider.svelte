<script lang="ts">
  interface Propriedades {
    rotulo: string;
    descricao?: string | null;
    valor: number | null;
    minimo: number;
    maximo: number;
    passo?: number;
    unidade?: string;
    desabilitado?: boolean;
    aoConfirmar: (valor: number) => void | Promise<void>;
  }

  let {
    rotulo,
    descricao = null,
    valor,
    minimo,
    maximo,
    passo = 1,
    unidade = '',
    desabilitado = false,
    aoConfirmar,
  }: Propriedades = $props();

  const id = $props.id();
  const descricaoId = $derived(descricao ? `${id}-descricao` : undefined);

  let otimista = $state<number | null>(null);

  const visual = $derived(otimista ?? valor ?? minimo);
  const textoValor = $derived(unidade ? `${visual} ${unidade}` : `${visual}`);

  function arrastar(evento: Event): void {
    const alvo = evento.currentTarget as HTMLInputElement;
    otimista = Number(alvo.value);
  }

  async function confirmar(evento: Event): Promise<void> {
    const alvo = evento.currentTarget as HTMLInputElement;
    const numero = Number(alvo.value);
    if (!Number.isFinite(numero)) return;
    otimista = numero;
    await aoConfirmar(numero);
    otimista = null;
  }
</script>

<div class="campo">
  <div class="cabecalho">
    <label class="rotulo" for={id}>{rotulo}</label>
    <span class="valor">{textoValor}</span>
  </div>
  {#if descricao}
    <p class="descricao" id={descricaoId}>{descricao}</p>
  {/if}
  <input
    class="controle"
    id={id}
    type="range"
    min={minimo}
    max={maximo}
    step={passo}
    value={visual}
    aria-valuetext={textoValor}
    aria-describedby={descricaoId}
    disabled={desabilitado}
    oninput={arrastar}
    onchange={(evento) => void confirmar(evento)}
  />
</div>

<style>
  .campo {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .cabecalho {
    display: block flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--tl-space-sm);
  }

  .rotulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
  }

  .valor {
    color: var(--tl-color-text-secondary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .descricao {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .controle {
    inline-size: 100%;
    margin: 0;
    accent-color: var(--tl-color-accent);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }
</style>
