<script module lang="ts">
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import type { LibraryItem, LibraryRecentAlbumEntry } from '../lib/ipc/types';

  export function itemDoRecente(item: LibraryItem): ItemTrilho {
    return {
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      tier: item.qualityTier,
      artistaId: item.artistId,
      albumId: item.albumId,
      explicito: item.explicit,
    };
  }

  export function rotaDoAlbumRecente(entrada: LibraryRecentAlbumEntry): string {
    const id = encodeURIComponent(entrada.album.id);
    return entrada.albumSaved ? `/detail/${id}?tipo=album` : `/library/recentes/${id}`;
  }

  export function rotuloDoAlbumRecente(entrada: LibraryRecentAlbumEntry): string {
    if (entrada.albumSaved) return 'Álbum salvo';
    const total = entrada.tracks?.length ?? 0;
    return total === 1 ? '1 faixa curtida' : `${total} faixas curtidas`;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { recentesAlbum, RecentesAlbum } from '../lib/recentesAlbum.svelte';

  let { colecao = recentesAlbum }: { colecao?: RecentesAlbum } = $props();

  onMount(() => {
    if (colecao.entradas.length === 0 && !colecao.carregando) void colecao.carregarPrimeira();
  });

  function abrir(entrada: LibraryRecentAlbumEntry): void {
    location.hash = `#${rotaDoAlbumRecente(entrada)}`;
  }
</script>

<section class="rota" aria-labelledby="recentes-title">
  <header class="cabecalho">
    <div class="titulos">
      <h1 id="recentes-title" data-focus-key="route-library-recentes" tabindex="-1">
        Adições recentes
      </h1>
      <p class="descricao">Álbuns salvos e álbuns com faixas curtidas, na ordem devolvida pelo core.</p>
    </div>

    <a class="ver-colecoes" href="#/library">Ver todas as coleções</a>
  </header>

  {#if colecao.carregando && colecao.entradas.length === 0}
    <Esqueleto variante="grade" rotulo="Carregando álbuns…" quantidade={8} />
  {:else if colecao.erro}
    <Falha
      mensagem={colecao.erro}
      offline={colecao.offline}
      aoTentarDeNovo={() => void colecao.carregarPrimeira()}
    />
  {:else if colecao.entradas.length === 0}
    <Vazio
      titulo="Nenhum álbum recente"
      corpo="Álbuns salvos e faixas curtidas aparecem aqui quando o core os devolver."
    />
  {:else}
    <div class="grade" aria-label="Álbuns adicionados recentemente">
      {#each colecao.entradas as entrada (entrada.album.id)}
        <article class="recente">
          <Cartao
            titulo={entrada.album.title}
            subtitulo={entrada.album.subtitle}
            imagemId={entrada.album.imageId}
            tipo="album"
            tier={entrada.album.qualityTier}
            artistaId={entrada.album.artistId}
            explicito={entrada.album.explicit}
            aoAbrir={() => abrir(entrada)}
            aoAbrirArtista={entrada.album.artistId
              ? () => {
                  location.hash = `#/detail/${encodeURIComponent(entrada.album.artistId!)}?tipo=artist`;
                }
              : null}
          />
          <p class="selo">{rotuloDoAlbumRecente(entrada)}</p>
        </article>
      {/each}
    </div>

    {#if colecao.temMais}
      <div class="mais">
        <Botao desabilitado={colecao.carregandoMais} aoClicar={() => void colecao.carregarMais()}>
          {colecao.carregandoMais ? 'Carregando…' : 'Carregar mais'}
        </Botao>
      </div>
    {/if}
  {/if}
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .cabecalho {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .titulos {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .descricao {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .ver-colecoes {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);

    &:hover,
    &:focus-visible {
      color: var(--tl-color-accent-bright);
    }
  }

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;
  }

  .recente {
    display: block grid;
    align-content: start;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .selo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .mais {
    display: block flex;
    justify-content: center;
    padding-block-start: var(--tl-space-sm);
  }
</style>
