<script lang="ts">
  import type { NomeIcone } from '../lib/navegacao';

  export type NomeGlifo =
    | NomeIcone
    | 'chevron'
    | 'recolher'
    | 'expandir'
    | 'anterior'
    | 'proxima'
    | 'tocar'
    | 'pausar'
    | 'embaralhar'
    | 'repetir'
    | 'repetir-1'
    | 'favorito'
    | 'reticencias'
    | 'reticencias-arredondadas'
    | 'letra'
    | 'fila'
    | 'dispositivo'
    | 'volume-mudo'
    | 'volume-baixo'
    | 'volume-alto'
    | 'volume-travado'
    | 'voltar'
    | 'avancar'
    | 'buscar'
    | 'aviso'
    | 'conta'
    | 'menu'
    | 'minimizar'
    | 'maximizar'
    | 'restaurar'
    | 'fechar'
    | 'adicionar'
    | 'confirmado'
    | 'explicito'
    | 'master';

  interface Propriedades {
    nome: NomeGlifo;
    tamanho?: 'padrao' | 'medio' | 'pequeno' | 'grande';
    preenchido?: boolean;
  }

  const glifos: Record<Exclude<NomeGlifo, 'explicito' | 'repetir-1' | 'master'>, string> = {
    musica: 'bx-music',
    radio: 'bx-radio',
    'lista-musica': 'bx-list-music',
    album: 'bx-album-covers',
    video: 'bx-movie-play',
    artista: 'bx-microphone-alt-2',
    compras: 'bx-shopping-bag-alt',
    salvar: 'bx-bookmark-alt',
    baixados: 'bx-arrow-to-bottom',
    recentes: 'bx-history',
    explorar: 'bx-globe',
    feed: 'bx-bell',
    biblioteca: 'bx-music-library',
    ajustes: 'bx-cog',
    entrar: 'bx-enter',
    chevron: 'bx-chevron-right',
    voltar: 'bx-chevron-left',
    avancar: 'bx-chevron-right',
    buscar: 'bx-search',
    aviso: 'bx-alert-triangle',
    conta: 'bx-user',
    recolher: 'bx-arrow-from-left',
    expandir: 'bx-arrow-from-right',
    anterior: 'bx-skip-previous',
    proxima: 'bx-skip-next',
    tocar: 'bx-play',
    pausar: 'bx-pause',
    embaralhar: 'bx-shuffle',
    repetir: 'bx-repeat',
    favorito: 'bx-heart',
    reticencias: 'bx-dots-horizontal',
    'reticencias-arredondadas': 'bx-dots-horizontal-rounded',
    letra: 'bx-captions',
    fila: 'bx-queue',
    dispositivo: 'bx-speaker',
    'volume-mudo': 'bx-volume-mute',
    'volume-baixo': 'bx-volume-low',
    'volume-alto': 'bx-volume-full',
    'volume-travado': 'bx-lock',
    menu: 'bx-menu',
    minimizar: 'bx-minimize',
    maximizar: 'bx-square',
    restaurar: 'bx-copy',
    fechar: 'bx-x',
    adicionar: 'bx-plus',
    confirmado: 'bx-check',
  };

  const SEMPRE_PREENCHIDOS: ReadonlySet<string> = new Set(['tocar']);

  let { nome, tamanho = 'padrao', preenchido = false }: Propriedades = $props();

  const cheio = $derived(preenchido || SEMPRE_PREENCHIDOS.has(nome));

  const classe = $derived(
    nome === 'explicito' || nome === 'repetir-1' || nome === 'master' ? '' : `${cheio ? 'bxf' : 'bx'} ${glifos[nome]}`
  );
</script>

<span class="icone" data-tamanho={tamanho} data-preenchido={cheio ? '' : undefined} aria-hidden="true">
  {#if nome === 'explicito'}
    <svg class="vetor" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><!--Boxicons v3.0.8 https://boxicons.com | License https://docs.boxicons.com/free--><path fill-rule="evenodd" d="M20 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2M9 8h6v2H11v1h3v2H11v1h4v2H9Z"></path></svg>
  {:else if nome === 'master'}
    <svg class="vetor" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path fill-rule="evenodd" d="M20 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2M6 16V8h2l4 4 4-4h2v8h-2v-4.2l-4 4-4-4V16Z"></path></svg>
  {:else if nome === 'repetir-1'}
    <svg class="vetor" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="m17,5H6c-1.1,0-2,.9-2,2v5h2v-5h11v3l5-4-5-4v3Z"/><path d="m18,17H7v-3l-5,4,5,4v-3h11c1.1,0,2-.9,2-2v-5h-2v5Z"/><path d="M12.5 8.5h-1.2l-1.3 1 .8 1.1.7-.5v4.9h1.7V8.5z"/></svg>
  {:else}
    <i class={classe} aria-hidden="true"></i>
  {/if}
</span>

<style>
  .icone {
    position: relative;
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-space-lg);
    block-size: var(--tl-space-lg);
    font-size: calc(var(--tl-space-lg) * 1.25);
    line-height: 1;

    &[data-tamanho='medio'] {
      inline-size: calc(var(--tl-space-lg) + var(--tl-space-xxs));
      block-size: calc(var(--tl-space-lg) + var(--tl-space-xxs));
      font-size: calc((var(--tl-space-lg) + var(--tl-space-xxs)) * 1.25);
    }

    &[data-tamanho='grande'] {
      inline-size: var(--tl-space-xl);
      block-size: var(--tl-space-xl);
      font-size: calc(var(--tl-space-xl) * 1.25);
    }

    &[data-tamanho='pequeno'] {
      inline-size: var(--tl-space-lg);
      block-size: var(--tl-space-lg);
      font-size: calc(var(--tl-space-lg) * 1.25);
    }
  }

  .icone > i {
    position: absolute;
    inset-block-start: 50%;
    inset-inline-start: 50%;
    translate: -50% 0;
    line-height: 0;
  }

  .icone > .vetor {
    inline-size: 100%;
    block-size: 100%;
    scale: 1.25;
  }
</style>
