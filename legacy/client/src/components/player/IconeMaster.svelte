<script lang="ts">
  import { tierConhecido } from '../../lib/tocador/qualidades';
  import Icone from '../Icone.svelte';

  interface Propriedades {
    tier?: string | null;
  }

  let { tier = null }: Propriedades = $props();

  const camada = $derived(tierConhecido(tier));
  const master = $derived(camada === 'hi_res' || camada === 'hi_res_192');
</script>

{#if master}
  <span class="master" data-tier={camada} role="img" aria-label="Master">
    <Icone nome="master" />
  </span>
{/if}

<style>
  .master {
    display: inline flex;
    align-items: center;
    flex: none;
    color: inherit;
  }
</style>
