<script lang="ts">
  import BotaoHistorico from './BotaoHistorico.svelte';
  import CampoBusca from './CampoBusca.svelte';
  import ContaNav from './ContaNav.svelte';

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

<nav class="barra" aria-label={rotulo}>
  <div class="grupo">{@render historico()}</div>
  <div class="lado">
    {@render busca()}
    <div class="grupo">{@render conta()}</div>
  </div>
</nav>

<style>
  .barra {
    container: barra / inline-size;
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-lg);
    padding-inline: var(--tl-size-page-padding);
  }

  .grupo {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    box-sizing: border-box;
    min-block-size: var(--tl-size-explore-chip);
    padding: var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: color-mix(in oklab, var(--tl-color-surface) 84%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-2);
  }

  .lado {
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }
</style>
