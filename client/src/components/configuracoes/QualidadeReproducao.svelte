<script lang="ts">
  import type { PlaybackQuality } from '../../lib/ipc/types';
  import { OPCOES_QUALIDADE, type OpcaoQualidade } from '../../lib/tocador/qualidades';

  interface Propriedades {
    qualidadePedida?: string | null;
    rotuloAtual: string | null;
    erro: string | null;
    opcoes?: readonly OpcaoQualidade[];
    aoEscolher: (qualidade: PlaybackQuality) => Promise<boolean>;
  }

  let {
    qualidadePedida = null,
    rotuloAtual,
    erro,
    opcoes = OPCOES_QUALIDADE,
    aoEscolher,
  }: Propriedades = $props();

  let escolhida = $state<PlaybackQuality | null>(null);
  let enviando = $state(false);

  $effect(() => {
    if (qualidadePedida) {
      escolhida = qualidadePedida as PlaybackQuality;
    }
  });

  async function escolher(qualidade: PlaybackQuality): Promise<void> {
    enviando = true;
    const aceita = await aoEscolher(qualidade);
    if (!aceita && escolhida === qualidade) escolhida = qualidadePedida as PlaybackQuality | null;
    enviando = false;
  }
</script>

<fieldset class="grupo" aria-busy={enviando} aria-describedby={erro ? 'qualidade-erro' : undefined}>
  <legend class="legenda">Qualidade de reprodução</legend>
  {#each opcoes as opcao (opcao.valor)}
    <label class="opcao">
      <input
        class="radio"
        type="radio"
        name="qualidade-reproducao"
        value={opcao.valor}
        bind:group={escolhida}
        onchange={() => void escolher(opcao.valor)}
      />
      <span class="opcao-texto">
        <span class="opcao-rotulo">{opcao.rotulo}</span>
        <span class="opcao-descricao">{opcao.descricao}</span>
      </span>
    </label>
  {/each}
  <p class="nota">
    {#if rotuloAtual}
      Tocando agora em {rotuloAtual}.
    {:else}
      A faixa atual mostra o formato entregue quando começar a tocar.
    {/if}
    A troca vale a partir da próxima faixa carregada.
  </p>
  {#if erro}
    <p id="qualidade-erro" class="erro" role="alert">{erro}</p>
  {/if}
</fieldset>

<style>
  .grupo {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    padding: 0;
    border: 0;
    min-inline-size: 0;
  }

  .legenda {
    margin-block-end: var(--tl-space-xs);
    padding: 0;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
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

    &:has(.radio:checked) {
      background-color: var(--tl-color-overlay-selected);
    }
  }

  .radio {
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
