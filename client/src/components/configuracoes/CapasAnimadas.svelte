<script lang="ts">
  import type { CoverQualityId } from '../../lib/ipc/types';

  interface Propriedades {
    animadas: boolean | null;
    erro: string | null;
    qualidade?: CoverQualityId | null;
    aoAlternarAnimadas: (ligada: boolean) => Promise<boolean>;
    aoEscolherQualidade?: (qualidade: CoverQualityId) => Promise<boolean>;
  }

  let {
    animadas,
    erro,
    aoAlternarAnimadas,
  }: Propriedades = $props();

  let ligada = $derived(animadas === true);
  let enviando = $state(false);

  const indisponivel = $derived(animadas === null);

  async function alternar(pedida: boolean): Promise<void> {
    ligada = pedida;
    enviando = true;
    const aceita = await aoAlternarAnimadas(pedida);
    if (!aceita) ligada = animadas === true;
    enviando = false;
  }
</script>

<section class="grupo" aria-busy={enviando} aria-labelledby="capas-animadas-titulo">
  <h3 id="capas-animadas-titulo" class="legenda">Capas animadas</h3>

  <label class="opcao">
    <input
      class="interruptor"
      type="checkbox"
      role="switch"
      checked={ligada}
      disabled={indisponivel || enviando}
      onchange={(evento) => void alternar(evento.currentTarget.checked)}
    />
    <span class="opcao-texto">
      <span class="opcao-rotulo">Capas animadas</span>
      <span class="opcao-descricao">
        Mostra o clipe em qualidade máxima no cabeçalho do álbum quando disponível. O player continua com a
        capa estática.
      </span>
    </span>
  </label>

  <p class="nota">
    {#if indisponivel}
      As preferências de capa não estão disponíveis agora.
    {:else}
      A troca vale para os próximos álbuns abertos. Os pesos são estimativas.
    {/if}
  </p>
  {#if erro}
    <p class="erro" role="alert">{erro}</p>
  {/if}
</section>

<style>
  .grupo {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    padding: 0;
    min-inline-size: 0;
  }

  .legenda {
    margin-block-end: var(--tl-space-xs);
    padding: 0;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
    font-weight: var(--tl-type-weight-regular);
  }

  .opcao {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    cursor: pointer;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
    }
  }

  .interruptor {
    margin: 0;
    margin-block-start: var(--tl-space-xxs);
    accent-color: var(--tl-color-accent);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .opcao-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
  }

  .opcao-rotulo {
    color: var(--tl-color-text-primary);
    font-weight: var(--tl-type-weight-medium);
  }

  .opcao-descricao,
  .nota {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
    text-wrap: pretty;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-size-caption);
    text-wrap: pretty;
  }
</style>
