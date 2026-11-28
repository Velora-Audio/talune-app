<script lang="ts">
  import BotaoHistorico from './BotaoHistorico.svelte';
  import CampoBusca from './CampoBusca.svelte';
  import ContaNav from './ContaNav.svelte';
  import { barraLateral } from '../../lib/barraLateral.svelte';
  import { plataforma } from '../../lib/janela/plataforma.svelte';

  interface Propriedades {
    logada: boolean;
    nome?: string | null;
    rotulo: string;
  }

  let { logada, nome = null, rotulo }: Propriedades = $props();
</script>

{#snippet historico()}
  <BotaoHistorico />
{/snippet}

{#snippet busca()}
  <CampoBusca />
{/snippet}

{#snippet conta()}
  <ContaNav {logada} {nome} />
{/snippet}

<nav
  class="barra"
  aria-label={rotulo}
  data-recuo={plataforma.sistema === 'macos' && barraLateral.recolhida}
  data-tauri-drag-region
>
  <div class="grupo" data-tauri-drag-region>{@render historico()}</div>
  {#if plataforma.sistema === 'macos'}
    <div class="arrasto" data-tauri-drag-region aria-hidden="true"></div>
  {/if}
  <div class="lado" data-tauri-drag-region>
    {@render busca()}
    <div class="grupo">{@render conta()}</div>
  </div>
</nav>

<style>
  .barra {
    position: sticky;
    inset-block-start: 0;
    z-index: var(--tl-z-sticky);
    container: barra / inline-size;
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-lg);
    padding-inline: var(--tl-size-page-padding);
  }

  .barra[data-recuo='true'] {
    padding-inline-start: var(--recuo-nav);
  }

  .grupo {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding: var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: color-mix(in oklab, var(--tl-color-surface) 84%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-2);
  }

  .arrasto {
    align-self: stretch;
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .lado {
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }
</style>
