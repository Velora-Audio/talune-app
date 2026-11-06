<script lang="ts">
  import { PASSO_SEEK } from '../../lib/tocador/maquinaSeek';
  import { formatarTempoMs, TRAVESSAO_TEMPO } from '../../lib/tocador/tempo';

  interface Propriedades {
    exibicaoMs: number;
    duracaoMs: number;
    fracao: number;
    desabilitado: boolean;
    aoPedir: (fracao: number) => void;
    aoConfirmar: (fracao: number) => void;
    aoCancelar: () => void;
  }

  let { exibicaoMs, duracaoMs, fracao, desabilitado, aoPedir, aoConfirmar, aoCancelar }: Propriedades =
    $props();

  const desconhecido = $derived(!(duracaoMs > 0));
  const bloqueado = $derived(desabilitado || desconhecido);
  const decorrido = $derived(desconhecido ? TRAVESSAO_TEMPO : formatarTempoMs(exibicaoMs));
  const total = $derived(desconhecido ? TRAVESSAO_TEMPO : formatarTempoMs(duracaoMs));

  function fracaoDo(evento: Event): number {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLInputElement)) return Number.NaN;
    return Number(alvo.value);
  }
</script>

<div class="busca-tempo">
  <span class="tempo">{decorrido}</span>
  <input
    class="trilho-tempo"
    type="range"
    data-focus-key="tocador-progresso"
    min="0"
    max="1"
    step={PASSO_SEEK}
    value={fracao}
    disabled={bloqueado}
    aria-disabled={bloqueado ? 'true' : undefined}
    aria-label="Posição da faixa"
    aria-valuemin={0}
    aria-valuemax={desconhecido ? 0 : duracaoMs}
    aria-valuenow={desconhecido ? 0 : Math.round(exibicaoMs)}
    aria-valuetext={desconhecido ? 'duração desconhecida' : `${decorrido} de ${total}`}
    title={desconhecido ? 'Duração desconhecida' : undefined}
    oninput={(evento) => aoPedir(fracaoDo(evento))}
    onchange={(evento) => aoConfirmar(fracaoDo(evento))}
    onkeydown={(evento) => {
      if (evento.key === 'Escape') aoCancelar();
    }}
  />
  <span class="tempo">{total}</span>
</div>

<style>
  .busca-tempo {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
  }

  .tempo {
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .trilho-tempo {
    inline-size: 100%;
    block-size: var(--tl-space-lg);
    margin: 0;
    accent-color: var(--tl-color-accent);
    background: transparent;

    &:disabled {
      opacity: var(--tl-opacity-disabled);
    }
  }
</style>
