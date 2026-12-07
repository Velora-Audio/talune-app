<script module lang="ts">
  import type {
    CatalogAlbumCredits,
    CatalogAlbumReview,
    CatalogArtistBio,
    CatalogDetailPage,
  } from '../lib/ipc/types';

  export interface CreditosInicial {
    pagina: CatalogDetailPage;
    credits: CatalogAlbumCredits | null;
    review: CatalogAlbumReview | null;
    bio: CatalogArtistBio | null;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Icone from '../components/Icone.svelte';
  import Segmentado from '../components/comum/Segmentado.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import { urlDaCapa } from '../lib/ipc/capas';
  import {
    catalogAlbum,
    catalogAlbumCredits,
    catalogAlbumReview,
    catalogArtistBio,
  } from '../lib/ipc/commands';

  type Aba = 'creditos' | 'info';

  let { params, inicial = null }: { params?: { albumId?: string }; inicial?: CreditosInicial | null } =
    $props();

  const TAMANHO_CAPA = 240;

  let remota = $state<CreditosInicial | null>(null);
  let erro = $state(false);
  let abaForcada = $state<Aba | null>(null);

  const dicio = $derived(dicionarioAtivo());
  const rotaId = $derived(params?.albumId?.trim() ?? '');
  const pagina = $derived(inicial?.pagina ?? remota?.pagina ?? null);
  const credits = $derived(inicial?.credits ?? remota?.credits ?? null);
  const review = $derived(inicial?.review ?? remota?.review ?? null);
  const bio = $derived(inicial?.bio ?? remota?.bio ?? null);
  const carregando = $derived(inicial === null && remota === null && !erro);
  const item = $derived(pagina?.item ?? null);
  const capa = $derived(
    item === null ? null : urlDaCapa(pagina?.images ?? null, item.imageId, TAMANHO_CAPA),
  );
  const papeis = $derived(credits?.roles ?? []);
  const aba = $derived(abaForcada ?? (review ? 'creditos' : 'info'));

  onMount(() => {
    if (inicial !== null) return;
    void carregar();
  });

  async function carregar(): Promise<void> {
    if (rotaId === '') {
      erro = true;
      return;
    }
    erro = false;
    try {
      const paginaAtual = await catalogAlbum(rotaId);
      const artistaId = paginaAtual.item?.artistId ?? null;
      const [creditsAtual, reviewAtual, bioAtual] = await Promise.all([
        catalogAlbumCredits(rotaId).catch(() => null),
        catalogAlbumReview(rotaId).catch(() => null),
        artistaId ? catalogArtistBio(artistaId).catch(() => null) : Promise.resolve(null),
      ]);
      remota = { pagina: paginaAtual, credits: creditsAtual, review: reviewAtual, bio: bioAtual };
    } catch {
      remota = null;
      erro = true;
    }
  }

  function escolher(nova: Aba): void {
    abaForcada = nova;
  }

  function aoTeclarAbas(evento: KeyboardEvent): void {
    if (evento.key !== 'ArrowRight' && evento.key !== 'ArrowLeft') return;
    evento.preventDefault();
    escolher(aba === 'creditos' ? 'info' : 'creditos');
  }
</script>

<section class="pagina" aria-labelledby="creditos-title">
  <h1 id="creditos-title" class="tl-visualmente-oculto" data-focus-key="route-creditos" tabindex="-1">
    {t(dicio, 'creditos.titulo')}
  </h1>

  {#if carregando && pagina === null}
    <Esqueleto rotulo={t(dicio, 'creditos.esqueleto')} variante="detalhe" quantidade={1} />
  {:else if erro && pagina === null}
    <Falha mensagem={t(dicio, 'creditos.erro')} aoTentarDeNovo={() => void carregar()} />
  {:else if item !== null}
    <header class="heroi">
      <div class="capa" aria-hidden="true">
        {#if capa}
          <img class="capa-imagem" src={capa} alt="" loading="lazy" />
        {:else}
          <Icone nome="album" tamanho="grande" />
        {/if}
      </div>
      <div class="heroi-texto">
        <p class="kicker">{t(dicio, 'creditos.titulo')}</p>
        <h2 class="titulo">{item.title}</h2>
        {#if item.subtitle}
          <p class="subtitulo">{item.subtitle}</p>
        {/if}
      </div>
    </header>

    <Segmentado rotulo={t(dicio, 'creditos.titulo')} aoTeclar={aoTeclarAbas}>
      <button
        type="button"
        class="aba"
        role="tab"
        aria-selected={aba === 'creditos'}
        tabindex={aba === 'creditos' ? 0 : -1}
        onclick={() => escolher('creditos')}
      >
        {t(dicio, 'creditos.aba-creditos')}
      </button>
      <button
        type="button"
        class="aba"
        role="tab"
        aria-selected={aba === 'info'}
        tabindex={aba === 'info' ? 0 : -1}
        onclick={() => escolher('info')}
      >
        {t(dicio, 'creditos.aba-info')}
      </button>
    </Segmentado>

    {#if aba === 'creditos'}
      <div class="painel" role="tabpanel">
        {#if review}
          <p class="resenha">{review.text}</p>
          <p class="fonte">{review.source}</p>
        {:else}
          <Vazio titulo={t(dicio, 'creditos.sem-review')} />
        {/if}
      </div>
    {:else}
      <div class="painel info" role="tabpanel">
        {#if papeis.length === 0 && !bio}
          <Vazio titulo={t(dicio, 'creditos.vazio')} />
        {:else}
          {#if papeis.length > 0}
            <ol class="cartoes">
              {#each papeis as papel (papel.role)}
                <li class="cartao">
                  <h3 class="papel">{papel.role}</h3>
                  <ul class="nomes">
                    {#each papel.contributors as pessoa (pessoa.name)}
                      <li>{pessoa.name}</li>
                    {/each}
                  </ul>
                </li>
              {/each}
            </ol>
          {/if}
          {#if bio}
            <section class="bio" aria-label={t(dicio, 'creditos.bio')}>
              <h3 class="bio-titulo">{t(dicio, 'creditos.bio')}</h3>
              <p class="bio-texto">{bio.text}</p>
              <p class="fonte">{bio.source}</p>
            </section>
          {/if}
        {/if}
      </div>
    {/if}
  {/if}
</section>

<style>
  .pagina {
    display: block grid;
    gap: var(--tl-space-lg);
    max-inline-size: var(--tl-size-content-max);
  }

  .heroi {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-lg);
  }

  .capa {
    display: block grid;
    place-items: center;
    flex: none;
    overflow: hidden;
    inline-size: var(--tl-size-visualizer);
    block-size: var(--tl-size-visualizer);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
  }

  .capa-imagem {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .heroi-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .kicker {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-eyebrow-size);
    font-weight: var(--tl-type-eyebrow-weight);
    letter-spacing: var(--tl-type-eyebrow-tracking);
    text-transform: var(--tl-type-eyebrow-transform);
  }

  .titulo {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-title-size);
    font-weight: var(--tl-type-title-weight);
    line-height: var(--tl-type-title-line-height);
    text-wrap: balance;
  }

  .subtitulo {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
  }

  .aba {
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-md);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);

    &:hover {
      color: var(--tl-color-text-primary);
    }

    &[aria-selected='true'] {
      background-color: var(--tl-color-text-primary);
      color: var(--tl-color-background);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .painel {
    min-block-size: var(--tl-size-visualizer);
  }

  .info {
    max-inline-size: 752px; /* token-pendente: coluna de informação 752px pedida no plano de telas */
  }

  .resenha {
    max-inline-size: 752px; /* token-pendente: coluna de resenha 752px pedida no plano de telas */
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
    line-height: var(--tl-type-body-line-height);
    text-wrap: pretty;
  }

  .fonte {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
  }

  .cartoes {
    display: block grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--tl-space-md);
    margin: var(--tl-space-none);
    padding: var(--tl-space-none);
    list-style: none;
  }

  .cartao {
    display: block grid;
    gap: var(--tl-space-xs);
    align-content: start;
    padding: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
  }

  .papel {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-eyebrow-size);
    font-weight: var(--tl-type-heading-weight);
    letter-spacing: var(--tl-type-eyebrow-tracking);
    text-transform: uppercase;
  }

  .nomes {
    display: block grid;
    gap: var(--tl-space-xxs);
    margin: var(--tl-space-none);
    padding: var(--tl-space-none);
    list-style: none;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
  }

  .bio {
    display: block grid;
    gap: var(--tl-space-xs);
    margin-block-start: var(--tl-space-lg);
  }

  .bio-titulo {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-heading-size);
    font-weight: var(--tl-type-heading-weight);
  }

  .bio-texto {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
    text-wrap: pretty;
  }
</style>
