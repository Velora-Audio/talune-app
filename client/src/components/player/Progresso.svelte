<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { tierConhecido } from '../../lib/tocador/qualidades';
  import { duracaoISO, formatarTempoMs, TRAVESSAO_TEMPO } from '../../lib/tocador/tempo';
  import Trilho from './Trilho.svelte';

  interface Propriedades {
    exibicaoMs: number;
    duracaoMs: number;
    fracao: number;
    desabilitado: boolean;
    tier?: string | null;
    embutido?: boolean;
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
    embutido = false,
    aoPedir,
    aoConfirmar,
    aoCancelar,
  }: Propriedades = $props();

  const camada = $derived(tierConhecido(tier));

  const dicio = $derived(dicionarioAtivo());
  const desconhecido = $derived(!(duracaoMs > 0));
  const bloqueado = $derived(desabilitado || desconhecido);
  const decorrido = $derived(desconhecido ? TRAVESSAO_TEMPO : formatarTempoMs(exibicaoMs));
  const total = $derived(desconhecido ? TRAVESSAO_TEMPO : formatarTempoMs(duracaoMs));
  const isoDecorrido = $derived(desconhecido ? null : duracaoISO(exibicaoMs));
  const isoTotal = $derived(desconhecido ? null : duracaoISO(duracaoMs));
  const textoPosicao = $derived(t(dicio, 'player.posicao-faixa'));
  const textoDuracao = $derived(
    desconhecido
      ? t(dicio, 'player.duracao-desconhecida')
      : t(dicio, 'player.tempo-de', { a: decorrido, b: total }),
  );
  const tituloDuracao = $derived(
    desconhecido ? t(dicio, 'player.duracao-desconhecida-titulo') : null,
  );
</script>

<div class="busca-tempo" data-variante={embutido ? 'embutida' : undefined} data-tier={camada ?? undefined}>
  {#if !embutido}
    <time class="tempo" datetime={isoDecorrido ?? undefined}>{decorrido}</time>
  {/if}
  <Trilho
    fracao={fracao}
    rotulo={textoPosicao}
    valorTexto={textoDuracao}
    valorAgora={desconhecido ? 0 : Math.round(exibicaoMs)}
    valorMaximo={desconhecido ? 0 : duracaoMs}
    foco="tocador-progresso"
    desabilitado={bloqueado}
    titulo={tituloDuracao}
    aoArrastar={aoPedir}
    aoSoltar={aoConfirmar}
    aoCancelar={aoCancelar}
  />
  {#if embutido}
    <p class="tempos">
      <time datetime={isoDecorrido ?? undefined}>{decorrido}</time>
      <span aria-hidden="true">/</span>
      <time datetime={isoTotal ?? undefined}>{total}</time>
    </p>
  {:else}
    <time class="tempo" datetime={isoTotal ?? undefined}>{total}</time>
  {/if}
</div>

<style>
  .busca-tempo {
    display: var(--progresso-exibivel, block grid);
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
  }

  .busca-tempo[data-variante='embutida'] {
    position: relative;
    display: var(--progresso-exibivel, block);
  }

  .tempo {
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .tempos {
    position: absolute;
    inset-block-end: 100%;
    inset-inline-end: 0;
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-overlay);
    color: var(--tl-color-text-secondary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    opacity: 0;
    pointer-events: none;
    white-space: nowrap;
  }

  .busca-tempo[data-variante='embutida']:hover .tempos,
  .busca-tempo[data-variante='embutida']:focus-within .tempos {
    opacity: 1;
  }

  @media (prefers-reduced-motion: no-preference) {
    .tempos {
      transition: opacity var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
