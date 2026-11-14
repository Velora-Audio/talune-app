<script module lang="ts">
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { ptBR } from '../../lib/i18n/pt-BR';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  export interface Filtro {
    id: string;
    rotulo: string;
    ativo: boolean;
    contagem?: number | null;
  }

  export interface Ordenacao {
    id: string;
    rotulo: string;
  }

  const FORMATO_CONTAGEM = new Intl.NumberFormat('pt-BR');

  export function formatarContagem(contagem: number, locale = 'pt-BR'): string {
    if (locale === 'pt-BR') return FORMATO_CONTAGEM.format(contagem);
    return new Intl.NumberFormat(locale).format(contagem);
  }

  export function descreverContagem(
    contagem: number,
    dicio?: Dicionario | null,
    locale = 'pt-BR',
  ): string {
    const base = dicio ?? ptBR;
    if (contagem === 0) return traduzir(base, 'comum.nenhum-resultado');
    if (contagem === 1) return traduzir(base, 'comum.um-resultado');
    return traduzir(base, 'comum.n-resultados', { n: formatarContagem(contagem, locale) });
  }
</script>

<script lang="ts">
  import { dicionarioAtivo, idiomaAtual, t } from '../../lib/i18n/index';

  interface Propriedades {
    filtros: Filtro[];
    aoAlternar: (id: string) => void;
    rotulo?: string | null;
    idPrefixo?: string | null;
    painelId?: string | null;
    ordenacoes?: Ordenacao[] | null;
    ordemAtual?: string | null;
    aoOrdenar?: ((id: string) => void) | null;
  }

  let {
    filtros,
    aoAlternar,
    rotulo = null,
    idPrefixo = null,
    painelId = null,
    ordenacoes = null,
    ordemAtual = null,
    aoOrdenar = null,
  }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const rotuloVisivel = $derived(rotulo ?? t(dicio, 'comum.filtros'));
  const idioma = $derived(idiomaAtual.atual);

  let temOrdem = $derived((ordenacoes?.length ?? 0) > 0 && aoOrdenar !== null);

  function escolherOrdem(evento: Event): void {
    const elemento = evento.currentTarget;
    if (!(elemento instanceof HTMLSelectElement)) return;
    aoOrdenar?.(elemento.value);
  }

  function navegarAbas(evento: KeyboardEvent): void {
    if (
      evento.key !== 'ArrowLeft' &&
      evento.key !== 'ArrowRight' &&
      evento.key !== 'Home' &&
      evento.key !== 'End'
    ) {
      return;
    }
    const alvo = evento.target;
    if (!(alvo instanceof HTMLElement) || alvo.getAttribute('role') !== 'tab') return;
    const lista = evento.currentTarget;
    if (!(lista instanceof HTMLElement)) return;
    const abas = [...lista.querySelectorAll<HTMLElement>('[role="tab"]')];
    const atual = abas.indexOf(alvo);
    if (atual === -1 || abas.length === 0) return;
    evento.preventDefault();
    const indice =
      evento.key === 'Home'
        ? 0
        : evento.key === 'End'
          ? abas.length - 1
          : (atual + (evento.key === 'ArrowRight' ? 1 : -1) + abas.length) % abas.length;
    const filtro = filtros[indice];
    const proxima = abas[indice];
    if (!filtro || !proxima) return;
    aoAlternar(filtro.id);
    proxima.focus();
  }
</script>

<div class="filtros">
  <div
    class="abas"
    role="tablist"
    aria-label={rotuloVisivel}
    tabindex="-1"
    onkeydown={navegarAbas}
  >
    {#each filtros as filtro (filtro.id)}
      <button
        type="button"
        class="aba"
        role="tab"
        id={idPrefixo ? `${idPrefixo}-${filtro.id}` : undefined}
        aria-selected={filtro.ativo}
        aria-controls={painelId ?? undefined}
        aria-label={filtro.contagem != null ? `${filtro.rotulo}: ${descreverContagem(filtro.contagem, dicio, idioma)}` : undefined}
        tabindex={filtro.ativo ? 0 : -1}
        onclick={() => aoAlternar(filtro.id)}
      >
        <span class="aba-rotulo">{filtro.rotulo}</span>
        {#if filtro.contagem != null}
          <span class="contagem" aria-hidden="true">{formatarContagem(filtro.contagem, idioma)}</span>
        {/if}
      </button>
    {/each}
  </div>

  {#if temOrdem}
    <label class="ordem">
      <span class="ordem-rotulo">{t(dicio, 'comum.ordem')}</span>
      <select class="ordem-selecao" value={ordemAtual ?? ''} onchange={escolherOrdem}>
        {#each ordenacoes ?? [] as opcao (opcao.id)}
          <option value={opcao.id}>{opcao.rotulo}</option>
        {/each}
      </select>
    </label>
  {/if}
</div>

<style>
  .filtros {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .abas {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .aba {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    white-space: nowrap;

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &[aria-selected='true'] {
      border-color: color-mix(in oklab, var(--tl-accent-efetivo) 50%, var(--tl-color-border));
      background: var(--tl-accent-efetivo-tint);
      color: var(--tl-accent-efetivo);
    }
  }

  .contagem {
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-size-micro);
    font-variant-numeric: tabular-nums;
    color: var(--tl-color-text-muted);
  }

  .aba[aria-selected='true'] .contagem {
    color: color-mix(in oklab, var(--tl-accent-efetivo) 70%, var(--tl-color-text-muted));
  }

  .ordem {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    margin-inline-start: auto;
    min-inline-size: 0;
  }

  .ordem-rotulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .ordem-selecao {
    min-block-size: var(--tl-size-control-height-desktop);
    max-inline-size: 100%;
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
  }

  @media (pointer: coarse) {
    .aba,
    .ordem-selecao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .aba {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        border-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
