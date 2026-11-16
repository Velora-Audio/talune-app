<script lang="ts">
  import { authLogout } from '../../lib/ipc/commands';
  import { sessaoAuth } from '../../lib/ipc/sessaoAuth.svelte';
  import { barraLateral } from '../../lib/barraLateral.svelte';
  import type { AcoesMenuApp } from '../../lib/janela/menuApp';
  import { construirMenu } from '../../lib/janela/menuApp';
  import { abrirMenuApp, type PontoMenu } from '../../lib/janela/menu';
  import { pedirNavegacao } from '../../lib/janela/navegacao';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import Icone from '../Icone.svelte';
  import BotoesJanela from './BotoesJanela.svelte';

  interface Propriedades {
    sobre?: boolean;
  }

  let { sobre = false }: Propriedades = $props();

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());

  let gatilho: HTMLButtonElement | undefined = $state(undefined);

  const acoes: AcoesMenuApp = {
    entrar: () => pedirNavegacao('/auth'),
    sair: () => {
      void authLogout()
        .then((estado) => sessaoAuth.aplicar(estado))
        .catch(() => undefined);
    },
    irPara: (rota) => pedirNavegacao(rota),
    alternarReproducao: () => void tocador.alternarReproducao(),
    proxima: () => void tocador.proxima(),
    anterior: () => void tocador.anterior(),
    alternarBarraLateral: () => barraLateral.alternar(),
  };

  function posicaoDoBotao(): PontoMenu | null {
    if (!gatilho) return null;
    const caixa = gatilho.getBoundingClientRect();
    return { x: caixa.left, y: caixa.bottom };
  }

  function abrirMenu(): void {
    const secoes = construirMenu({
      logada: sessaoAuth.logada,
      tocando: tocador.tocando,
      temFaixa: tocador.faixaId !== '',
      recolhida: barraLateral.recolhida,
    });
    void abrirMenuApp({ secoes, acoes }, posicaoDoBotao()).catch(() => undefined);
  }
</script>

<div class="barra" data-sobre={sobre ? '' : undefined}>
  <div class="marca">
    <button
      type="button"
      class="menu-botao"
      data-focus-key="janela-menu"
      aria-haspopup="menu"
      aria-label={t(dicio, 'janela.menu-app')}
      title={t(dicio, 'janela.menu')}
      bind:this={gatilho}
      onclick={abrirMenu}
    >
      <Icone nome="menu" tamanho="medio" />
    </button>
    <a
      class="nome"
      href="#/"
      title={t(dicio, 'janela.musica')}
      onclick={(e) => {
        e.preventDefault();
        pedirNavegacao('/');
      }}
    >Talune</a>
  </div>
  <div class="arrasto" data-tauri-drag-region></div>
  <BotoesJanela />
</div>

<style>
  .barra[data-sobre] {
    z-index: var(--tl-z-toast);
    background-color: transparent;
  }

  .barra[data-sobre] .marca {
    display: none;
  }

  .barra {
    position: relative;
    z-index: var(--tl-z-dialog);
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    grid-column: 1 / -1;
    grid-row: 1;
    align-items: center;
    block-size: var(--tl-size-player-action);
    min-inline-size: 0;
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    user-select: none;
  }

  .marca {
    grid-column: 1;
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-inline: var(--tl-space-xs);
    color: var(--tl-color-text-primary);
  }

  .nome {
    padding-inline-end: var(--tl-space-sm);
    font-size: var(--tl-type-size-caption);
    font-weight: var(--tl-type-weight-regular);
    color: inherit;
    text-decoration: none;
    cursor: pointer;

    &:hover {
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }
  .menu-botao {
    display: block flex;
    align-items: center;
    justify-content: center;
    inline-size: calc(var(--tl-space-xl) + var(--tl-space-xs));
    block-size: calc(var(--tl-space-xl) + var(--tl-space-xs));
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }
  }

  .arrasto {
    grid-column: 2;
    block-size: 100%;
    min-inline-size: 0;
  }
</style>
