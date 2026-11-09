<script lang="ts">
  import Icone, { type NomeGlifo } from '../components/Icone.svelte';

  interface Atalho {
    id: string;
    rotulo: string;
    rota: string;
    descricao: string;
    glifo: NomeGlifo;
  }

  const atalhos: Atalho[] = [
    {
      id: 'pesquisar',
      rotulo: 'Pesquisar',
      rota: '/search',
      descricao: 'Artistas, álbuns, playlists e faixas do catálogo.',
      glifo: 'buscar',
    },
    {
      id: 'colecao',
      rotulo: 'Coleção',
      rota: '/library',
      descricao: 'Álbuns, artistas, faixas e playlists da sua biblioteca.',
      glifo: 'biblioteca',
    },
    {
      id: 'musica',
      rotulo: 'Música',
      rota: '/',
      descricao: 'A Home com os feeds For you, Editorial e Uploads.',
      glifo: 'musica',
    },
  ];
</script>

<section class="rota" aria-labelledby="explore-title">
  <h1 id="explore-title" data-focus-key="route-explore" tabindex="-1">Explorar</h1>
  <p class="nota-rota">
    A navegação por gêneros e novidades chega quando o core expuser o catálogo de
    exploração. Enquanto isso, estes atalhos levam às áreas que já existem.
  </p>
  <ul class="atalhos">
    {#each atalhos as atalho (atalho.id)}
      <li>
        <a class="atalho" href={'#' + atalho.rota}>
          <span class="atalho-icone"><Icone nome={atalho.glifo} /></span>
          <span class="atalho-texto">
            <span class="atalho-rotulo">{atalho.rotulo}</span>
            <span class="atalho-descricao">{atalho.descricao}</span>
          </span>
          <Icone nome="avancar" />
        </a>
      </li>
    {/each}
  </ul>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
  }

  .nota-rota {
    max-inline-size: 60ch;
    color: var(--tl-color-text-secondary);
    text-wrap: pretty;
  }

  .atalhos {
    display: block grid;
    gap: var(--tl-space-sm);
    max-inline-size: 60ch;
  }

  .atalho {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    color: var(--tl-color-text-secondary);
    transition:
      background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
      color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .atalho-icone {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-control-height-desktop);
    block-size: var(--tl-size-control-height-desktop);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-overlay);
    color: var(--tl-color-text-primary);
  }

  .atalho-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    flex: 1;
    min-inline-size: 0;
  }

  .atalho-rotulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .atalho-descricao {
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }
</style>
