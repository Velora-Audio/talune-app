<script module lang="ts">
  import { animarPainel } from './Volume.svelte';
  import { ptBR } from '../../lib/i18n/pt-BR';
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  export function subtituloQualidade(
    rotuloAtual?: string | null,
    dicio?: Dicionario | null,
  ): string {
    const atual = rotuloAtual?.trim() ?? '';
    if (atual.length > 0) {
      return atual;
    }
    return traduzir(dicio ?? ptBR, 'player.qualidade.padrao');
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
  import type { PlaybackQuality } from '../../lib/ipc/types';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { opcoesDeQualidade } from '../../lib/tocador/qualidades';
  import Icone from '../Icone.svelte';
  import SeloQualidade from './SeloQualidade.svelte';

  interface Propriedades {
    aberta: boolean;
    qualidadeAtual: string | null;
    rotuloAtual?: string | null;
    erro?: string | null;
    aoEscolher: (qualidade: PlaybackQuality) => void | Promise<boolean>;
    aoFechar: () => void;
  }

  let {
    aberta,
    qualidadeAtual,
    rotuloAtual = null,
    erro = null,
    aoEscolher,
    aoFechar,
  }: Propriedades = $props();

  const id = $props.id();

  let painel = $state<HTMLDivElement | null>(null);

  const dicio = $derived(dicionarioAtivo());
  const opcoes = $derived(opcoesDeQualidade(undefined, dicio));
  const subtitulo = $derived(subtituloQualidade(rotuloAtual, dicio));
  const erroVisivel = $derived((erro?.trim().length ?? 0) > 0);
  const indiceSelecionado = $derived(opcoes.findIndex((opcao) => opcao.valor === qualidadeAtual));

  function montar(no: HTMLDivElement) {
    painel = no;
    animarPainel(no, true);
    const alvo = no.querySelectorAll<HTMLElement>('[role="radio"]')[Math.max(indiceSelecionado, 0)];
    (alvo ?? no).focus();
    return () => {
      painel = null;
    };
  }

  function foraDoConjunto(alvo: EventTarget | null): boolean {
    const conjunto = painel?.parentElement;
    return !(alvo instanceof Node && conjunto?.contains(alvo));
  }

  function fechar(devolverFoco: boolean): void {
    const gatilho = painel?.parentElement?.querySelector<HTMLElement>(
      '[data-focus-key="tocador-qualidade"]',
    );
    aoFechar();
    if (devolverFoco) gatilho?.focus();
  }

  function aoApontarFora(evento: PointerEvent): void {
    if (aberta && foraDoConjunto(evento.target)) fechar(false);
  }

  function aoFocarFora(evento: FocusEvent): void {
    if (aberta && foraDoConjunto(evento.target)) fechar(false);
  }

  function aoTeclar(evento: KeyboardEvent): void {
    if (!aberta || evento.key !== 'Escape' || evento.defaultPrevented) return;
    evento.preventDefault();
    fechar(!foraDoConjunto(document.activeElement));
  }

  function moverSelecao(evento: KeyboardEvent): void {
    const atual = opcoes.findIndex((opcao) => opcao.valor === qualidadeAtual);
    const destino = indicePorTecla(evento.key, atual, opcoes.length);
    const raiz = evento.currentTarget;
    if (destino === null || !(raiz instanceof HTMLElement)) {
      return;
    }
    const opcao = opcoes[destino];
    if (opcao === undefined) {
      return;
    }
    evento.preventDefault();
    raiz.querySelectorAll<HTMLElement>('[role="radio"]')[destino]?.focus();
  }
</script>

<svelte:window onpointerdown={aoApontarFora} onfocusin={aoFocarFora} onkeydown={aoTeclar} />

{#if aberta}
  <div
    class="painel"
    role="dialog"
    aria-labelledby={`${id}-titulo`}
    tabindex="-1"
    {@attach montar}
  >
    <div class="cabecalho">
      <h2 class="titulo" id={`${id}-titulo`}>{t(dicio, 'player.qualidade.titulo')}</h2>
      <p class="subtitulo">{subtitulo}</p>
    </div>
    <div
      class="opcoes"
      role="radiogroup"
      aria-label={t(dicio, 'player.qualidade.titulo')}
      tabindex="-1"
      onkeydown={moverSelecao}
    >
      {#each opcoes as opcao, indice (opcao.valor)}
        <button
          type="button"
          class="opcao"
          role="radio"
          aria-checked={opcao.valor === qualidadeAtual}
          tabindex={indiceSelecionado === indice || (indiceSelecionado === -1 && indice === 0) ? 0 : -1}
          onclick={() => {
            void aoEscolher(opcao.valor);
            fechar(true);
          }}
        >
          <span class="opcao-titulo">{opcao.rotulo}</span>
          <SeloQualidade rotulo={opcao.selo} tier={opcao.tier} />
          <span class="opcao-marca" aria-hidden="true">
            <Icone nome="confirmado" />
          </span>
        </button>
      {/each}
    </div>
    {#if erroVisivel}
      <p class="erro" role="alert">{erro}</p>
    {/if}
  </div>
{/if}

<style>
  .painel {
    position: absolute;
    inset-block-end: calc(100% + var(--tl-space-sm));
    inset-inline-end: 0;
    z-index: var(--tl-z-overlay);
    display: block grid;
    gap: var(--tl-space-sm);
    inline-size: max-content;
    max-inline-size: var(--tl-size-queue-panel);
    padding: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface-overlay);
    color: var(--tl-color-text-primary);
    box-shadow: var(--tl-elevation-2);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .titulo {
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    color: var(--tl-color-text-primary);
  }

  .subtitulo {
    margin-block-start: var(--tl-space-xxs);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .opcoes {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .opcao {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: transparent;
    color: var(--tl-color-text-secondary);
    text-align: start;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-checked='true'] {
      border-color: color-mix(in oklab, var(--tl-accent-efetivo) 50%, transparent);
      background-color: var(--tl-accent-efetivo-tint);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .opcao-titulo {
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    color: var(--tl-color-text-primary);
  }

  .opcao-marca {
    color: var(--tl-accent-efetivo);
    opacity: 0;
  }

  .opcao[aria-checked='true'] .opcao-marca {
    opacity: 1;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  @media (prefers-reduced-motion: no-preference) {
    .opcao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        border-color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
