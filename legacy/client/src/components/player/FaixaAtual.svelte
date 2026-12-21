<script lang="ts">
  import type { QueueSource } from '../../lib/ipc/types';
  import type { FotoFaixa } from '../../lib/tocador/Tocador.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { destinoDaOrigem, linhaDaOrigem, rotuloOrigemTocandoDe } from '../../lib/tocador/origem';
  import { artistasDaFaixa, destinoDaFaixa } from '../../lib/tocador/linksDaFaixa';
  import { tocandoAgora } from '../../lib/tocador/tocandoAgora.svelte';
  import Icone from '../Icone.svelte';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';

  interface Propriedades {
    trackId: string;
    foto: FotoFaixa | null;
    origem: QueueSource | null;
    lcd?: boolean;
  }

  let { trackId, foto, origem, lcd = false }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const vazio = $derived(trackId === '');
  const atual = $derived(foto !== null && foto.idFaixa === trackId ? foto : null);
  const titulo = $derived.by(() => {
    if (vazio) return t(dicio, 'player.nada-tocando');
    if (atual === null) return t(dicio, 'player.carregando');
    return atual.titulo ?? t(dicio, 'player.titulo-indisponivel');
  });
  const pendente = $derived(!vazio && atual === null);
  const tituloReal = $derived(atual?.titulo ?? null);
  const linhaSecundaria = $derived(atual?.artista ?? atual?.album ?? null);
  const linhaOrigem = $derived(linhaDaOrigem(origem, dicio));
  const rotuloOrigem = $derived(rotuloOrigemTocandoDe(dicio));
  const destinoOrigem = $derived(destinoDaOrigem(origem));
  const destinoFaixa = $derived(destinoDaFaixa(atual, trackId));
  const artistasLinkaveis = $derived(artistasDaFaixa(atual));
</script>

<div
  class="agora"
  data-lcd={lcd ? '' : undefined}
  data-placeholder={pendente ? '' : undefined}
>
  <button
    type="button"
    class="capa"
    aria-label={t(dicio, 'player.tocando-agora.abrir')}
    disabled={vazio}
    title={vazio ? t(dicio, 'player.nada-tocando') : undefined}
    onclick={() => tocandoAgora.abrir()}
  >
    {#if atual?.capa}
      {#key atual.capa}
        <img class="capa-imagem" src={atual.capa} alt="" {@attach falhaDeCapa(atual.capa)} />
      {/key}
    {:else}
      <Icone nome="musica" />
    {/if}
  </button>
  <div class="faixa-texto" aria-live="polite" aria-atomic="true">
    {#if destinoFaixa}
      <a class={['titulo', 'titulo-link']} href={destinoFaixa} title={tituloReal ?? undefined}>
        {titulo}
      </a>
    {:else}
      <p class={['titulo', pendente && 'carregando']} title={tituloReal ?? undefined}>
        {titulo}
      </p>
    {/if}
    {#if artistasLinkaveis.length > 0}
      <p class="origem" title={linhaSecundaria}>
        {#each artistasLinkaveis as artista, indice (artista.destino)}
          {#if indice > 0}, {/if}<a class="origem-link" href={artista.destino}>{artista.nome}</a>
        {/each}
      </p>
    {:else if pendente}
      <p class="origem origem-placeholder" aria-hidden="true"><span class="barra"></span></p>
    {:else if !vazio && linhaSecundaria}
      <p class="origem" title={linhaSecundaria}>{linhaSecundaria}</p>
    {/if}
    {#if !vazio && linhaOrigem}
      {#if destinoOrigem}
        <a class={['fila-origem', 'fila-origem-link']} href={destinoOrigem} title={linhaOrigem.texto}>
          <span class="fila-origem-icone" aria-hidden="true">{linhaOrigem.icone}</span>
          <span class="tl-visualmente-oculto">{rotuloOrigem}:</span>{' '}{linhaOrigem.texto}
        </a>
      {:else}
        <p class="fila-origem" title={linhaOrigem.texto}>
          <span class="fila-origem-icone" aria-hidden="true">{linhaOrigem.icone}</span>
          <span class="tl-visualmente-oculto">{rotuloOrigem}:</span>{' '}{linhaOrigem.texto}
        </p>
      {/if}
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

    &:hover:not(:disabled) {
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &:disabled {
      cursor: default;
    }
  }

  .agora[data-lcd] {
    grid-template-columns: var(--tl-size-cover-row) minmax(0, 1fr);
    gap: var(--tl-space-sm);
  }

  .agora[data-lcd] .capa {
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    border-radius: var(--tl-radius-sm);
  }

  .agora[data-lcd] .faixa-texto {
    gap: 0;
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

  .origem-placeholder {
    display: block flex;
    align-items: center;
    min-block-size: 1lh;
  }

  .barra {
    display: block flow;
    inline-size: calc(var(--tl-space-xxxl) * 2);
    max-inline-size: 100%;
    block-size: calc(var(--tl-type-caption-size) * 0.75);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-text-muted);
    opacity: var(--tl-opacity-disabled);
  }

  .fila-origem {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    overflow: hidden;
    max-inline-size: 100%;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .fila-origem-link {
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

  .fila-origem-icone {
    flex: none;
  }

  @media (prefers-reduced-motion: no-preference) {
    .barra {
      animation: respirar calc(var(--tl-motion-backdrop) * 2) ease-in-out infinite alternate;
    }

    @keyframes respirar {
      to {
        opacity: var(--tl-opacity-muted);
      }
    }
  }
</style>
