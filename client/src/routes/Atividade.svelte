<script module lang="ts">
  import { mensagemDoErro } from '../lib/ipc/falha';

  export function descreverErroAtividade(erro: unknown): string {
    return mensagemDoErro(erro, 'Não foi possível carregar a atividade.');
  }

  export function rotuloMes(month: string): string {
    const [ano, mes] = month.split('-');
    const meses = [
      'janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho',
      'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro',
    ];
    const indice = Number.parseInt(mes ?? '', 10) - 1;
    return `${meses[indice] ?? mes} de ${ano}`;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { activityTimeline, activityTopArtists } from '../lib/ipc/commands';
  import type { AtividadeArtistas, AtividadeMes } from '../lib/ipc/types';

  let meses = $state<AtividadeMes[]>([]);
  let artistas = $state<AtividadeArtistas | null>(null);
  let mesAtivo = $state<string | null>(null);
  let carregando = $state(true);
  let erro = $state<string | null>(null);

  async function escolher(month: string): Promise<void> {
    mesAtivo = month;
    try {
      artistas = await activityTopArtists(month);
    } catch (falha) {
      erro = descreverErroAtividade(falha);
    }
  }

  async function carregar(): Promise<void> {
    carregando = true;
    erro = null;
    try {
      meses = await activityTimeline();
      const primeiro = meses[0];
      if (primeiro) await escolher(primeiro.month);
    } catch (falha) {
      erro = descreverErroAtividade(falha);
    } finally {
      carregando = false;
    }
  }

  onMount(carregar);
</script>

<section class="atividade">
  <h1>Minha atividade</h1>
  {#if carregando}
    <Esqueleto rotulo="Carregando" />
  {:else if erro}
    <Falha mensagem={erro} />
  {:else if meses.length === 0}
    <Vazio titulo="Sem atividade ainda" />
  {:else}
    <div class="meses">
      {#each meses as mes}
        <button
          type="button"
          class="mes"
          class:ativo={mes.month === mesAtivo}
          onclick={() => void escolher(mes.month)}
        >
          {rotuloMes(mes.month)}
        </button>
      {/each}
    </div>
    {#if artistas}
      <ol>
        {#each artistas.artists as artista}
          <li>{artista.title}</li>
        {/each}
      </ol>
    {/if}
  {/if}
</section>

<style>
  .atividade {
    padding-block: var(--tl-space-page);
    padding-inline: var(--tl-space-page);
  }

  .meses {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
  }

  .mes {
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  .mes.ativo {
    border-color: var(--tl-color-accent);
  }
</style>
