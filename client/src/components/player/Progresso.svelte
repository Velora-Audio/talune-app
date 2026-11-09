<script lang="ts">
  import { tierConhecido } from '../../lib/tocador/qualidades';
  import { duracaoISO, formatarTempoMs, TRAVESSAO_TEMPO } from '../../lib/tocador/tempo';
  import Trilho from './Trilho.svelte';

  interface Propriedades {
    exibicaoMs: number;
    duracaoMs: number;
    fracao: number;
    desabilitado: boolean;
    tier?: string | null;
    aoPedir: (fracao: number) => void;
    aoConfirmar: (fracao: number) => void;
    aoCancelar: () => void;
  }

  let {
    exibicaoMs,
    duracaoMs,
    fracao,
    desabilitado,
    tier = null,
    aoPedir,
    aoConfirmar,
    aoCancelar,
  }: Propriedades = $props();

  const camada = $derived(tierConhecido(tier));

  const desconhecido = $derived(!(duracaoMs > 0));
  const bloqueado = $derived(desabilitado || desconhecido);
  const decorrido = $derived(desconhecido ? TRAVESSAO_TEMPO : formatarTempoMs(exibicaoMs));
  const total = $derived(desconhecido ? TRAVESSAO_TEMPO : formatarTempoMs(duracaoMs));
  const isoDecorrido = $derived(desconhecido ? null : duracaoISO(exibicaoMs));
  const isoTotal = $derived(desconhecido ? null : duracaoISO(duracaoMs));
</script>

<div class="busca-tempo" data-tier={camada ?? undefined}>
  <time class="tempo" datetime={isoDecorrido ?? undefined}>{decorrido}</time>
  <Trilho
    fracao={fracao}
    rotulo="Posição da faixa"
    valorTexto={desconhecido ? 'duração desconhecida' : `${decorrido} de ${total}`}
    valorAgora={desconhecido ? 0 : Math.round(exibicaoMs)}
    valorMaximo={desconhecido ? 0 : duracaoMs}
    foco="tocador-progresso"
    desabilitado={bloqueado}
    titulo={desconhecido ? 'Duração desconhecida' : null}
    aoArrastar={aoPedir}
    aoSoltar={aoConfirmar}
    aoCancelar={aoCancelar}
  />
  <time class="tempo" datetime={isoTotal ?? undefined}>{total}</time>
</div>

<style>
  .busca-tempo {
    display: var(--progresso-exibivel, block grid);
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
</style>
