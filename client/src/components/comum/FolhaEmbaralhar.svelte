<script module lang="ts">
  export interface EscopoEmbaralhar {
    id: string;
    rotulo: string;
  }

  export function escopoInicial(
    escopos: readonly EscopoEmbaralhar[],
    atual: string | null | undefined,
  ): string | null {
    if (atual !== null && atual !== undefined && escopos.some((escopo) => escopo.id === atual)) {
      return atual;
    }
    return escopos[0]?.id ?? null;
  }

  export function escolherEscopo(id: string | null, aoEscolher: (id: string) => void): boolean {
    if (id === null) {
      return false;
    }
    aoEscolher(id);
    return true;
  }

  export function indicePorTecla(tecla: string, atual: number, total: number): number | null {
    if (total <= 0) {
      return null;
    }
    switch (tecla) {
      case 'ArrowDown':
      case 'ArrowRight':
        return atual < 0 ? 0 : (atual + 1) % total;
      case 'ArrowUp':
      case 'ArrowLeft':
        return atual < 0 ? total - 1 : (atual - 1 + total) % total;
      case 'Home':
        return 0;
      case 'End':
        return total - 1;
      default:
        return null;
    }
  }
</script>

<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import Dialogo from './Dialogo.svelte';

  interface Propriedades {
    aberta: boolean;
    escopos: EscopoEmbaralhar[];
    escopoAtual?: string | null;
    semente?: string | null;
    aoEscolher: (id: string) => void;
    aoFechar: () => void;
  }

  let {
    aberta,
    escopos,
    escopoAtual = null,
    semente = null,
    aoEscolher,
    aoFechar,
  }: Propriedades = $props();

  let escolhido = $state<string | null>(null);

  const dicio = $derived(dicionarioAtivo());
  const selecionado = $derived(escolhido ?? escopoInicial(escopos, escopoAtual));
  const sementeVisivel = $derived((semente?.trim().length ?? 0) > 0);

  function confirmar(): void {
    escolherEscopo(selecionado, aoEscolher);
    fechar();
  }

  function moverSelecao(evento: KeyboardEvent): void {
    const atual = escopos.findIndex((escopo) => escopo.id === selecionado);
    const destino = indicePorTecla(evento.key, atual, escopos.length);
    const raiz = evento.currentTarget;
    if (destino === null || !(raiz instanceof HTMLElement)) {
      return;
    }
    const escopo = escopos[destino];
    if (escopo === undefined) {
      return;
    }
    evento.preventDefault();
    escolhido = escopo.id;
    raiz.querySelectorAll<HTMLElement>('[role="radio"]')[destino]?.focus();
  }

  function fechar(): void {
    escolhido = null;
    aoFechar();
  }
</script>

{#if aberta}
  <Dialogo
    titulo={t(dicio, 'comum.embaralhar-titulo')}
    descricao={t(dicio, 'comum.embaralhar-desc')}
    textoConfirmar={t(dicio, 'comum.embaralhar')}
    tomConfirmar="primario"
    aoConfirmar={confirmar}
    aoCancelar={fechar}
  >
    <div
      class="escopos"
      role="radiogroup"
      aria-label={t(dicio, 'comum.escopo')}
      tabindex="-1"
      onkeydown={moverSelecao}
    >
      {#each escopos as escopo (escopo.id)}
        <button
          type="button"
          class="escopo"
          role="radio"
          aria-checked={selecionado === escopo.id}
          tabindex={selecionado === escopo.id ? 0 : -1}
          onclick={() => (escolhido = escopo.id)}
        >
          <span class="escopo-rotulo">{escopo.rotulo}</span>
        </button>
      {/each}
    </div>

    {#if sementeVisivel}
      <p class="semente">
        <span class="semente-selo">{t(dicio, 'comum.semente')} <span class="semente-valor">{semente}</span></span>
        <span class="semente-nota">{t(dicio, 'comum.semente-nota')}</span>
      </p>
    {/if}
  </Dialogo>
{/if}

<style>
  .escopos {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .escopo {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-block-size: var(--tl-size-control-height-desktop);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    text-align: start;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-checked='true'] {
      border-color: color-mix(in oklab, var(--tl-color-accent) 50%, transparent);
      background-color: var(--tl-color-accent-tint);
      color: var(--tl-color-text-primary);
    }
  }

  .escopo-rotulo {
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .semente {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .semente-selo {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-accent);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-size-micro);
  }

  .semente-valor {
    font-variant-numeric: tabular-nums;
  }

  @media (pointer: coarse) {
    .escopo {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .escopo {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        border-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
