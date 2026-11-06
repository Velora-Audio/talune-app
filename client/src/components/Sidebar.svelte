<script lang="ts">
  import { router } from 'svelte-spa-router';
  import Icone from './Icone.svelte';
  import { secoesVisiveis, type Destino } from '../lib/navegacao';

  interface Propriedades {
    logada: boolean;
  }

  let { logada }: Propriedades = $props();

  const secoes = $derived(secoesVisiveis(logada));
  let navegacao: HTMLElement | undefined = $state(undefined);
  let recolhida = $state(false);

  function alternarRecolhimento(): void {
    recolhida = !recolhida;
  }

  $effect(() => {
    navegacao?.addEventListener('keydown', moverFoco);
    return () => navegacao?.removeEventListener('keydown', moverFoco);
  });

  function moverFoco(evento: KeyboardEvent): void {
    if (
      evento.key !== 'ArrowDown' &&
      evento.key !== 'ArrowUp' &&
      evento.key !== 'Home' &&
      evento.key !== 'End'
    ) {
      return;
    }
    const raiz = evento.currentTarget;
    if (!(raiz instanceof HTMLElement)) {
      return;
    }
    const alvos = [...raiz.querySelectorAll('a[href], summary')].filter(
      (alvo): alvo is HTMLElement => alvo instanceof HTMLElement && alvo.offsetParent !== null,
    );
    if (alvos.length === 0) {
      return;
    }
    evento.preventDefault();
    if (evento.key === 'Home') {
      alvos[0]?.focus();
      return;
    }
    if (evento.key === 'End') {
      alvos.at(-1)?.focus();
      return;
    }
    const atual = alvos.indexOf(document.activeElement as HTMLElement);
    const passo = evento.key === 'ArrowDown' ? 1 : -1;
    alvos[(atual + passo + alvos.length) % alvos.length]?.focus();
  }

  function rotaAtual(rota: string): 'page' | undefined {
    return router.location === rota ? 'page' : undefined;
  }
</script>

{#snippet destino(item: Destino)}
  <a
    class="item"
    href={'#' + item.rota}
    aria-current={rotaAtual(item.rota)}
    aria-label={item.rotulo}
    title={recolhida ? item.rotulo : undefined}
  >
    <Icone nome={item.icone} />
    <span class="rotulo">{item.rotulo}</span>
  </a>
{/snippet}

<aside class="trilho" data-recolhida={recolhida}>
  <div class="cabecalho">
    <a class="marca" href="#/" aria-label="Talune, início">
      <svg class="simbolo" viewBox="0 0 41 28" aria-hidden="true">
        <path
          d="M8.82,28c-2.753,0 -4.911,-0.892 -6.475,-2.675c-1.564,-1.783 -2.345,-4.272 -2.345,-7.465l0,-17.26l7.5,0l0,15.48c0,2.067 0.323,3.578 0.97,4.535c0.647,0.957 1.65,1.435 3.01,1.435c1.54,0 2.73,-0.525 3.57,-1.575c0.84,-1.05 1.26,-2.628 1.26,-4.735l0,-15.14l6.76,0l0.167,4.385c0.234,-0.584 0.509,-1.107 0.828,-1.57c0.823,-1.197 1.847,-2.065 3.07,-2.605c1.223,-0.54 2.568,-0.81 4.035,-0.81c1.933,0 3.578,0.42 4.935,1.26c1.357,0.84 2.395,2.018 3.115,3.535c0.72,1.517 1.08,3.308 1.08,5.375l0,17.23l-7.5,0l0,-14.74c0,-1.433 -0.122,-2.648 -0.366,-3.645c-0.243,-0.997 -0.667,-1.757 -1.27,-2.28c-0.603,-0.523 -1.431,-0.785 -2.484,-0.785c-1.553,0 -2.753,0.577 -3.6,1.73c-0.847,1.153 -1.27,2.813 -1.27,4.98l0,14.74l-6.82,0l-0.118,-4.337c-0.486,1.17 -1.146,2.134 -1.981,2.893c-1.5,1.363 -3.523,2.045 -6.071,2.044Z"
        />
      </svg>
    </a>
    <button
      type="button"
      class="recolher"
      aria-expanded={!recolhida}
      aria-label={recolhida ? 'Expandir barra lateral' : 'Recolher barra lateral'}
      title={recolhida ? 'Expandir barra lateral' : 'Recolher barra lateral'}
      onclick={alternarRecolhimento}
    >
      <Icone nome={recolhida ? 'expandir' : 'recolher'} />
    </button>
  </div>

  <nav class="navegacao" aria-label="Principal" bind:this={navegacao}>
    <ul class="grupo">
      {#each secoes.principal as item (item.rota)}
        <li>{@render destino(item)}</li>
      {/each}
    </ul>

    {#if secoes.colecao.length > 0}
      <details class="colecao" open>
        <summary
          class="item"
          aria-label="Coleção"
          title={recolhida ? 'Coleção' : undefined}
        >
          <Icone nome="biblioteca" />
          <span class="rotulo">Coleção</span>
          <span class="chevron"><Icone nome="chevron" /></span>
        </summary>
        <ul class="grupo painel" aria-label="Coleção">
          {#each secoes.colecao as item (item.rota)}
            <li>{@render destino(item)}</li>
          {/each}
        </ul>
      </details>
    {/if}
  </nav>

  <ul class="grupo rodape">
    {#each secoes.rodape as item (item.rota)}
      <li>{@render destino(item)}</li>
    {/each}
  </ul>
</aside>

<style>
  .trilho {
    z-index: var(--tl-z-content);
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-lg);
    inline-size: var(--tl-size-rail);
    block-size: 100%;
    padding-block: var(--tl-space-lg) var(--tl-space-md);
    padding-inline: var(--tl-space-md);
    border-inline-end: var(--tl-size-hairline) solid var(--tl-color-border);
    background-color: color-mix(in oklab, var(--tl-color-surface) 62%, var(--tl-color-background));
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-sm);
    padding-block-end: var(--tl-space-md);
  }

  .recolher {
    display: block flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);
    transition: color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover {
      color: var(--tl-color-text-primary);
    }
  }

  .marca {
    display: block flex;
    align-items: center;
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-text-primary);
    transition: color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover {
      color: var(--tl-color-focus);
    }
  }

  .simbolo {
    inline-size: auto;
    block-size: var(--tl-space-xl);
    fill: currentColor;
  }

  .navegacao {
    display: block flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: var(--tl-space-lg);
    min-block-size: 0;
    overflow-block: auto;
    overscroll-behavior-block: contain;
    scrollbar-gutter: stable;
  }

  .grupo {
    display: block grid;
    gap: var(--tl-space-xxs);
  }

  .item {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    position: relative;
    min-block-size: var(--tl-size-sidebar-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    cursor: pointer;
    transition:
      background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
      color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &[aria-current='page'] {
      background-color: var(--tl-color-overlay-selected);
      color: var(--tl-color-text-primary);

      &::before {
        content: '';
        position: absolute;
        inset-inline-start: 0;
        inset-block: var(--tl-space-sm);
        inline-size: calc(var(--tl-size-hairline) * 2);
        border-radius: var(--tl-radius-pill);
        background-color: var(--tl-color-accent);
      }
    }
  }

  .rotulo {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .colecao {
    summary {
      list-style: none;

      &::marker,
      &::-webkit-details-marker {
        display: none;
      }
    }

    .chevron {
      display: block flex;
      color: var(--tl-color-text-muted);
    }

    &[open] .chevron {
      rotate: 90deg;
    }
  }

  .painel {
    margin-block-start: var(--tl-space-xxs);
    padding-inline-start: var(--tl-space-md);
  }

  .rodape {
    margin-block-start: auto;
    padding-block-start: var(--tl-space-sm);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .trilho[data-recolhida='true'] {
    inline-size: var(--tl-size-rail-collapsed);

    .cabecalho {
      display: block grid;
      place-items: center;
    }

    .marca,
    .recolher {
      grid-area: 1 / 1;
    }

    .recolher {
      opacity: 0;
    }

    .cabecalho:is(:hover, :focus-within) {
      .marca {
        opacity: 0;
      }

      .recolher {
        opacity: 1;
      }
    }

    .rotulo,
    .chevron {
      display: none;
    }

    .item {
      justify-content: center;
    }

    .painel {
      padding-inline-start: 0;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .trilho {
      transition: inline-size var(--tl-motion-base) var(--tl-motion-easing-standard);
    }

    .trilho[data-recolhida='true'] {
      .marca,
      .recolher {
        transition:
          opacity var(--tl-motion-fast) var(--tl-motion-easing-standard),
          scale var(--tl-motion-fast) var(--tl-motion-easing-standard);
      }

      .recolher {
        scale: 0.6;
      }

      .cabecalho:is(:hover, :focus-within) {
        .marca {
          scale: 0.6;
        }

        .recolher {
          scale: 1;
        }
      }
    }

    .chevron {
      transition: rotate var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
