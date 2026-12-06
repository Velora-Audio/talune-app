<script module lang="ts">
  import { mensagemDoErro } from '../lib/ipc/falha';
  import type { UploadLancamento } from '../lib/ipc/types';

  export function descreverErroUploads(erro: unknown): string {
    return mensagemDoErro(erro, 'Não foi possível carregar os envios.');
  }

  export function rotuloLancamento(item: UploadLancamento): string {
    return `${item.title} — ${item.artistName} (${item.tracks} faixas)`;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { uploadsDeleteRelease, uploadsList } from '../lib/ipc/commands';

  let itens = $state<UploadLancamento[]>([]);
  let carregando = $state(true);
  let erro = $state<string | null>(null);

  async function carregar(): Promise<void> {
    carregando = true;
    erro = null;
    try {
      const pagina = await uploadsList();
      itens = pagina.items;
    } catch (falha) {
      erro = descreverErroUploads(falha);
    } finally {
      carregando = false;
    }
  }

  async function apagar(id: string): Promise<void> {
    try {
      await uploadsDeleteRelease(id);
      itens = itens.filter((item) => item.id !== id);
    } catch (falha) {
      erro = descreverErroUploads(falha);
    }
  }

  onMount(carregar);
</script>

<section class="uploads">
  <h1>Envios</h1>
  {#if carregando}
    <Esqueleto rotulo="Carregando" />
  {:else if erro}
    <Falha mensagem={erro} />
  {:else if itens.length === 0}
    <Vazio titulo="Nenhum envio ainda" />
  {:else}
    <ul>
      {#each itens as item}
        <li>
          <span>{rotuloLancamento(item)}</span>
          <Botao aoClicar={() => void apagar(item.id)}>Apagar</Botao>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .uploads {
    padding-block: var(--tl-space-page);
    padding-inline: var(--tl-space-page);
  }

  ul {
    display: block grid;
    gap: var(--tl-space-md);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }
</style>
