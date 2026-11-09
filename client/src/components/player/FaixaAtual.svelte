<script lang="ts">
  import type { FotoFaixa } from '../../lib/tocador/Tocador.svelte';
  import Icone from '../Icone.svelte';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';

  interface Propriedades {
    trackId: string;
    foto: FotoFaixa | null;
    origem: string | null;
  }

  let { trackId, foto, origem }: Propriedades = $props();

  const vazio = $derived(trackId === '');
  const atual = $derived(foto !== null && foto.idFaixa === trackId ? foto : null);
  const titulo = $derived.by(() => {
    if (vazio) return 'Nada tocando';
    if (atual === null) return 'Carregando…';
    return atual.titulo ?? 'Título indisponível';
  });
  const tituloReal = $derived(atual?.titulo ?? null);
  const linhaSecundaria = $derived(atual?.artista ?? atual?.album ?? origem);
  const destinoFaixa = $derived(
    !vazio && atual?.albumId ? `#/detail/${encodeURIComponent(atual.albumId)}?tipo=album&faixa=${encodeURIComponent(trackId)}` : null,
  );
  const artistasLinkaveis = $derived.by(() => {
    if (vazio || atual === null) return [];
    const lista = atual.artistas ?? [];
    const base =
      lista.length > 0
        ? lista
        : atual.artista && atual.artistaId
          ? [{ id: atual.artistaId, name: atual.artista }]
          : [];
    return base.map((artista) => ({
      nome: artista.name,
      destino: `#/detail/${encodeURIComponent(artista.id)}?tipo=artist`,
    }));
  });
</script>

<div class="agora">
  <div class="capa" aria-hidden="true">
    {#if atual?.capa}
      <img class="capa-imagem" src={atual.capa} alt="" {@attach falhaDeCapa(atual.capa)} />
    {:else}
      <Icone nome="musica" />
    {/if}
  </div>
  <div class="faixa-texto" aria-live="polite" aria-atomic="true">
    {#if destinoFaixa}
      <a class={['titulo', 'titulo-link']} href={destinoFaixa} title={tituloReal ?? undefined}>
        {titulo}
      </a>
    {:else}
      <p class={['titulo', atual === null && !vazio && 'carregando']} title={tituloReal ?? undefined}>
        {titulo}
      </p>
    {/if}
    {#if artistasLinkaveis.length > 0}
      <p class="origem" title={linhaSecundaria}>
        {#each artistasLinkaveis as artista, indice (artista.destino)}
          {#if indice > 0}, {/if}<a class="origem-link" href={artista.destino}>{artista.nome}</a>
        {/each}
      </p>
    {:else if !vazio && linhaSecundaria}
      <p class="origem" title={linhaSecundaria}>{linhaSecundaria}</p>
    {/if}
  </div>
</div>

<style>
  .agora {
    display: block grid;
    grid-template-columns: var(--tl-size-cover-player) minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .capa {
    display: block grid;
    place-items: center;
    overflow: hidden;
    inline-size: var(--tl-size-cover-player);
    block-size: var(--tl-size-cover-player);
    border-radius: var(--tl-radius-md);
    background: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
  }

  .capa-imagem {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .faixa-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    text-wrap: balance;
    white-space: nowrap;
  }

  .titulo.carregando {
    color: var(--tl-color-text-muted);
  }

  .titulo-link,
  .origem-link {
    color: inherit;
    border-radius: var(--tl-radius-sm);

    &:hover {
      color: var(--tl-color-text-primary);
      text-decoration: underline;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .origem {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
