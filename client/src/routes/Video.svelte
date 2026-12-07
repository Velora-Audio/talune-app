<script module lang="ts">
  import type { CatalogAlbumCredits, VideoResultado } from '../lib/ipc/types';

  export interface VideoInicial {
    video: VideoResultado;
    credits: CatalogAlbumCredits | null;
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
  import { catalogAlbumCredits, videoGet } from '../lib/ipc/commands';

  type Aba = 'creditos' | 'similar';

  let { params, inicial = null }: { params?: { id?: string }; inicial?: VideoInicial | null } =
    $props();

  let remota = $state<VideoInicial | null>(null);
  let erro = $state(false);
  let aba = $state<Aba>('creditos');

  const dicio = $derived(dicionarioAtivo());
  const rotaId = $derived(params?.id?.trim() ?? '');
  const video = $derived(inicial?.video ?? remota?.video ?? null);
  const credits = $derived(inicial?.credits ?? remota?.credits ?? null);
  const carregando = $derived(inicial === null && remota === null && !erro);
  const src = $derived(
    video === null ? null : `data:${video.mime};base64,${video.dataBase64}`,
  );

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
      const [videoAtual, creditsAtual] = await Promise.all([
        videoGet(rotaId),
        catalogAlbumCredits(rotaId).catch(() => null),
      ]);
      remota = { video: videoAtual, credits: creditsAtual };
    } catch {
      remota = null;
      erro = true;
    }
  }

  function fechar(): void {
    window.history.back();
  }

  function aoTeclarAbas(evento: KeyboardEvent): void {
    if (evento.key !== 'ArrowRight' && evento.key !== 'ArrowLeft') return;
    evento.preventDefault();
    aba = aba === 'creditos' ? 'similar' : 'creditos';
  }
</script>

<section class="pagina" aria-labelledby="video-title">
  <header class="topo">
    <h1 id="video-title" class="tl-visualmente-oculto" data-focus-key="route-video" tabindex="-1">
      {t(dicio, 'video.titulo')}
    </h1>
    <button type="button" class="fechar" aria-label={t(dicio, 'video.fechar')} onclick={fechar}>
      <Icone nome="fechar" />
    </button>
  </header>

  {#if carregando && video === null}
    <div class="quadro espera" role="status" aria-label={t(dicio, 'video.esqueleto')}>
      <Esqueleto rotulo={t(dicio, 'video.esqueleto')} variante="detalhe" quantidade={1} />
    </div>
  {:else if erro && video === null}
    <Falha mensagem={t(dicio, 'video.erro')} aoTentarDeNovo={() => void carregar()} />
  {:else if src !== null}
    <div class="quadro">
      <video class="midia" {src} controls playsinline>
        <track kind="captions" />
      </video>
    </div>

    <Segmentado rotulo={t(dicio, 'video.titulo')} aoTeclar={aoTeclarAbas}>
      <button
        type="button"
        class="aba"
        role="tab"
        aria-selected={aba === 'creditos'}
        tabindex={aba === 'creditos' ? 0 : -1}
        onclick={() => (aba = 'creditos')}
      >
        {t(dicio, 'video.creditos')}
      </button>
      <button
        type="button"
        class="aba"
        role="tab"
        aria-selected={aba === 'similar'}
        tabindex={aba === 'similar' ? 0 : -1}
        onclick={() => (aba = 'similar')}
      >
        {t(dicio, 'video.similar')}
      </button>
    </Segmentado>

    {#if aba === 'creditos'}
      <div class="painel" role="tabpanel">
        {#if credits === null || credits.roles.length === 0}
          <Vazio titulo={t(dicio, 'creditos.vazio')} />
        {:else}
          <dl class="papeis">
            {#each credits.roles as papel (papel.role)}
              <div class="papel">
                <dt>{papel.role}</dt>
                <dd>
                  {#each papel.contributors as pessoa, indice (pessoa.name)}
                    {#if indice > 0}{', '}{/if}{pessoa.name}
                  {/each}
                </dd>
              </div>
            {/each}
          </dl>
        {/if}
      </div>
    {:else}
      <div class="painel" role="tabpanel">
        <Vazio titulo={t(dicio, 'video.similar-vazio')} glifo="video" />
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

  .topo {
    display: block flex;
    justify-content: end;
  }

  .fechar {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .quadro {
    overflow: hidden;
    aspect-ratio: 16 / 9;
    max-block-size: calc(100dvb - var(--tl-size-top-bar) - var(--tl-size-player-bar));
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface-raised);
  }

  .espera {
    display: block grid;
    place-items: center;
    padding: var(--tl-space-lg);
  }

  .midia {
    inline-size: 100%;
    block-size: 100%;
    object-fit: contain;
    background-color: var(--tl-color-scrim);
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

  .papeis {
    display: block grid;
    gap: var(--tl-space-sm);
    margin: var(--tl-space-none);
  }

  .papel {
    display: block grid;
    gap: var(--tl-space-xxs);

    dt {
      color: var(--tl-color-text-secondary);
      font-size: var(--tl-type-caption-size);
      text-transform: uppercase;
    }

    dd {
      margin: var(--tl-space-none);
      color: var(--tl-color-text-primary);
      font-size: var(--tl-type-body-small-size);
    }
  }
</style>
