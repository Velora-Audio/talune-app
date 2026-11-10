<script lang="ts">
  interface Propriedades {
    album?: boolean;
    favorito?: boolean;
    menu?: boolean;
  }

  let { album = true, favorito = false, menu = false }: Propriedades = $props();
</script>

<div class="cabecalho-colunas">
  <span class="espaco-numero" aria-hidden="true"></span>
  <span class="coluna">Música</span>
  <span class="coluna">Artista</span>
  {#if album}
    <span class="coluna coluna-album">Álbum</span>
  {/if}
  <span class="grupo-acoes">
    {#if favorito}
      <span class="espaco-acao" aria-hidden="true"></span>
    {/if}
    <span class="duracao">Duração</span>
    {#if menu}
      <span class="espaco-acao" aria-hidden="true"></span>
    {/if}
  </span>
</div>

<style>
  .cabecalho-colunas {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: uppercase;
  }

  .espaco-numero {
    flex: none;
    inline-size: calc(var(--tl-space-lg) + var(--tl-space-xs));
  }

  .coluna {
    flex: 1 1 0;
    min-inline-size: 0;
  }

  .coluna-album {
    display: none;
  }

  @media (inline-size > 50rem) { /* token-pendente: breakpoint coluna album */
    .coluna-album {
      display: block flow;
    }
  }

  .grupo-acoes {
    display: block flex;
    flex: none;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .espaco-acao {
    flex: none;
    inline-size: var(--tl-size-player-action);
  }

  .duracao {
    flex: none;
    inline-size: calc(var(--tl-space-xxxl) + var(--tl-space-sm));
    text-align: end;
  }
</style>
