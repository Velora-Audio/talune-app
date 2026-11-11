<script module lang="ts">
  import type { LibraryRecentAlbumEntry, QueueSource } from '../lib/ipc/types';

  export function faixasDoAlbumRecente(entrada: LibraryRecentAlbumEntry) {
    return entrada.tracks ?? [];
  }

  export function origemDoAlbumRecente(entrada: LibraryRecentAlbumEntry): QueueSource {
    return {
      kind: 'album',
      title: entrada.album.title,
      itemType: 'album',
      itemId: entrada.album.id,
    };
  }

  export function rotuloDasFaixasCurtidas(quantidade: number, itemCount: number | null): string {
    if (itemCount === null) {
      return quantidade === 1 ? '1 faixa curtida' : `${quantidade} faixas curtidas`;
    }
    return `${quantidade} de ${itemCount} faixas curtidas`;
  }
</script>

<script lang="ts">
  import CabecalhoAlbum from '../components/comum/CabecalhoAlbum.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { catalogAlbum } from '../lib/ipc/commands';
  import { engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import type { CatalogDetailPage } from '../lib/ipc/types';
  import { recentesAlbum, type RecentesAlbum } from '../lib/recentesAlbum.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  let {
    params,
    colecao = recentesAlbum,
  }: { params?: { albumId?: string }; colecao?: RecentesAlbum } = $props();

  const tocador = getTocador();

  let entrada = $state<LibraryRecentAlbumEntry | null>(null);
  let pagina = $state<CatalogDetailPage | null>(null);
  let carregando = $state(true);
  let erro = $state<string | null>(null);
  let offline = $state(false);
  let selecionada = $state<string | null>(null);
  let pedidoAtual = 0;

  const albumId = $derived(params?.albumId?.trim() ?? '');
  const faixas = $derived(entrada === null ? [] : faixasDoAlbumRecente(entrada));
  const imagens = $derived(pagina?.images ?? null);
  const item = $derived(pagina?.item ?? null);

  $effect(() => {
    if (albumId) void carregar();
  });

  async function carregar(): Promise<void> {
    const pedido = ++pedidoAtual;
    carregando = true;
    erro = null;
    offline = false;
    entrada = null;
    pagina = null;
    selecionada = null;
    try {
      const [detalhe, recente] = await Promise.all([
        catalogAlbum(albumId),
        colecao.buscarEntrada(albumId),
      ]);
      if (pedido !== pedidoAtual) return;
      pagina = detalhe;
      entrada = recente;
      if (recente === null) erro = 'Esta adição recente não foi encontrada.';
    } catch (falha) {
      if (pedido !== pedidoAtual) return;
      erro = mensagemDoErro(falha, 'Não foi possível carregar o álbum.');
      offline = engineIndisponivel(falha, erro);
    } finally {
      if (pedido === pedidoAtual) carregando = false;
    }
  }

  async function reproduzir(indice: number): Promise<void> {
    const atual = entrada;
    const alvo = faixas[indice];
    if (atual === null || alvo === undefined) return;
    if (alvo.id === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      faixas.map((faixa) => faixa.id),
      indice,
      origemDoAlbumRecente(atual),
    );
  }
</script>

<section class="rota" aria-label="Álbum com faixas curtidas">
  <a class="voltar" href="#/library/recentes">Voltar para Adições recentes</a>

  {#if carregando}
    <Esqueleto variante="detalhe" rotulo="Carregando álbum" quantidade={4} />
  {:else if erro}
    <Falha
      mensagem={erro}
      offline={offline}
      aoTentarDeNovo={() => void carregar()}
    />
  {:else if entrada && item}
    <div class="conteudo">
      <CabecalhoAlbum
        titulo={item.title}
        artista={item.subtitle ?? entrada.album.subtitle ?? 'Vários Artistas'}
        artistaId={item.artistId}
        imagemId={item.imageId}
        videoCoverId={item.videoCoverId}
        images={imagens}
        releaseDate={item.releaseDate}
        itemCount={item.itemCount ?? faixas.length}
        durationMs={item.durationMs}
        qualityTier={item.qualityTier}
        explicito={item.explicit}
        aoReproduzir={() => void reproduzir(0)}
      />

      {#if faixas.length === 0}
        <Vazio titulo="Nenhuma faixa curtida" corpo="O core não devolveu faixas para esta entrada." />
      {:else}
        <p class="resumo">
          {rotuloDasFaixasCurtidas(faixas.length, item.itemCount)}
        </p>
        <div class="lista-faixas" aria-label="Faixas curtidas deste álbum">
          {#each faixas as faixa, indice (faixa.id)}
            <LinhaFaixa
              id={faixa.id}
              titulo={faixa.title}
              numero={faixa.trackNumber ?? indice + 1}
              imagemId={null}
              images={imagens}
              duracaoMs={faixa.durationMs}
              tier={faixa.qualityTier}
              artistaId={faixa.artistId}
              explicito={faixa.explicit}
              favorita={true}
              tocando={tocador.faixaId === faixa.id && tocador.tocando}
              selecionada={faixa.id === selecionada}
              aoTocar={() => void reproduzir(indice)}
              aoSelecionar={(id) => {
                selecionada = id;
              }}
            />
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .voltar {
    justify-self: start;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);

    &:hover,
    &:focus-visible {
      color: var(--tl-color-text-primary);
    }
  }

  .conteudo {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
  }

  .lista-faixas {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .resumo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }
</style>
