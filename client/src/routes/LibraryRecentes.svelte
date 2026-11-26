<script module lang="ts">
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { rotuloDeTitulo } from '../lib/rotulo';
  import type { LibraryItem, LibraryRecentAlbumEntry } from '../lib/ipc/types';
  import type { Dicionario } from '../lib/i18n/dicionario';
  import { dicionarioAtivo, formatarNumero, idiomaAtual, t } from '../lib/i18n/index';

  const OPCOES_DATA = { day: 'numeric', month: 'short', year: 'numeric' } as const;

  export function itemDoRecente(item: LibraryItem): ItemTrilho {
    return {
      id: item.id,
      titulo: rotuloDeTitulo(item.id, item.title),
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type,
      artistaId: item.artistId,
      albumId: item.albumId,
      explicito: item.explicit,
    };
  }

  export function rotaDoAlbumRecente(entrada: LibraryRecentAlbumEntry): string {
    const id = encodeURIComponent(entrada.album.id);
    return entrada.albumSaved ? `/detail/${id}?tipo=album` : `/library/recentes/${id}`;
  }

  export function idsParaTocarRecente(entrada: LibraryRecentAlbumEntry): string[] {
    const ids: string[] = [];
    for (const faixa of entrada.tracks ?? []) {
      if (faixa.id.length > 0) ids.push(faixa.id);
    }
    return ids;
  }

  export function rotuloDoAlbumRecente(
    entrada: LibraryRecentAlbumEntry,
    dicio?: Dicionario,
    locale = 'pt-BR',
  ): string {
    if (!dicio) {
      if (entrada.albumSaved) return 'Álbum salvo';
      const total = entrada.tracks?.length ?? 0;
      return total === 1 ? '1 faixa curtida' : `${total} faixas curtidas`;
    }
    if (entrada.albumSaved) return t(dicio, 'biblioteca.recentes.selo.salvo');
    const total = entrada.tracks?.length ?? 0;
    if (total === 1) return t(dicio, 'biblioteca.recentes.selo.uma');
    return t(dicio, 'biblioteca.recentes.selo.outras', { total: formatarNumero(total, locale) });
  }

  export function rotuloDasCurtidas(
    entrada: LibraryRecentAlbumEntry,
    dicio?: Dicionario,
    locale = 'pt-BR',
  ): string | null {
    const total = entrada.tracks?.length ?? 0;
    if (total === 0) return null;
    if (!dicio) return total === 1 ? '1 faixa curtida' : `${total} faixas curtidas`;
    if (total === 1) return t(dicio, 'biblioteca.recentes.selo.uma');
    return t(dicio, 'biblioteca.recentes.selo.outras', { total: formatarNumero(total, locale) });
  }

  export function dataDoAlbumRecente(entrada: LibraryRecentAlbumEntry): string {
    return new Date(entrada.addedAt).toISOString();
  }

  export function textoDaData(iso: string, dicio?: Dicionario, locale = 'pt-BR'): string {
    const data = new Intl.DateTimeFormat(locale, OPCOES_DATA).format(new Date(iso));
    if (!dicio) return `Adicionado em ${data}`;
    return t(dicio, 'biblioteca.recentes.dataAdicao', { data });
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { colecaoSync } from '../lib/colecaoSync.svelte';
  import { MOLDE_DE_CAPA_LOCAL } from '../lib/ipc/capas';
  import { catalogAlbum } from '../lib/ipc/commands';
  import { recentesAlbum, RecentesAlbum } from '../lib/recentesAlbum.svelte';
  import {
    mensagemDeFila,
    mensagemFilaVazia,
    reproduzirEntradaRecente,
    type ModoReproducao,
  } from '../lib/colecaoTocar';
  import { rotuloTotal } from '../lib/colecaoTexto';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  let { colecao = recentesAlbum }: { colecao?: RecentesAlbum } = $props();

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());
  const idioma = $derived(idiomaAtual.atual);

  let preparando = $state(false);
  let ocupadoId = $state<string | null>(null);
  let erroFila = $state<string | null>(null);
  const sincronizando = $derived(colecaoSync.estado === 'sincronizando');
  const semSessao = $derived(colecao.codigo === 'unauthorized');

  $effect(() => {
    if (semSessao) sessaoAuth.encerrar();
  });

  onMount(() => {
    void preparar();
  });

  async function preparar(): Promise<void> {
    if (preparando) return;
    preparando = true;
    try {
      if (colecao.entradas.length === 0 && !colecao.carregando) {
        await colecao.carregarPrimeira();
      }
      const estado = colecaoSync.estado;
      if (estado === 'desconhecido' || estado === 'sincronizando') {
        const resposta = await colecaoSync.garantir();
        if (resposta !== null) await colecao.carregarPrimeira(true);
      }
    } finally {
      preparando = false;
    }
  }

  async function tentarSincronizar(): Promise<void> {
    await colecaoSync.atualizar();
    if (colecao.entradas.length === 0 && !colecao.carregando) {
      await colecao.carregarPrimeira();
    }
  }

  function abrir(entrada: LibraryRecentAlbumEntry): void {
    location.hash = `#${rotaDoAlbumRecente(entrada)}`;
  }

  async function ouvir(entrada: LibraryRecentAlbumEntry, modo: ModoReproducao): Promise<void> {
    if (ocupadoId !== null) return;
    const id = entrada.album.id;
    ocupadoId = id;
    erroFila = null;
    try {
      const ok = await reproduzirEntradaRecente(tocador, () => catalogAlbum(id), entrada, modo);
      if (!ok) erroFila = mensagemFilaVazia(dicio);
    } catch (falha) {
      erroFila = mensagemDeFila(falha, dicio);
    } finally {
      if (ocupadoId === id) ocupadoId = null;
    }
  }
</script>

<section class="rota" aria-labelledby="recentes-title">
  <header class="cabecalho-colecao">
    <div class="titulos">
      <h1 id="recentes-title" class="titulo-colecao" data-focus-key="route-library-recentes" tabindex="-1">
        {t(dicio, 'biblioteca.grupo.recentes')}
      </h1>
      {#if colecao.entradas.length > 0}
        <p class="total">{rotuloTotal(colecao.total, dicio, idioma)}</p>
      {/if}
    </div>
  </header>


  {#if sincronizando && colecao.entradas.length === 0}
    <div class="sincronizacao" role="status">
      <p>{t(dicio, 'biblioteca.sincronizando')}</p>
      <Botao aoClicar={() => colecaoSync.cancelar()}>{t(dicio, 'biblioteca.cancelar')}</Botao>
    </div>
  {:else if colecao.entradas.length === 0 && (semSessao || (colecaoSync.estado === 'falha' && colecaoSync.exigeLogin))}
    <article class="convite" aria-labelledby="recentes-convite">
      <p class="convite-chamada">{t(dicio, 'so-com-sessao')}</p>
      <div class="convite-corpo">
        <h2 id="recentes-convite" class="convite-titulo">{t(dicio, 'entre-sincronizar')}</h2>
        <p class="convite-texto">
          {t(dicio, 'biblioteca.recentes.convite.texto')}
        </p>
        <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
      </div>
    </article>
  {/if}

  {#if colecaoSync.estado === 'falha' && colecao.entradas.length > 0}
    <p class="erro" role="alert">{colecaoSync.erro ?? t(dicio, 'biblioteca.sinc.falha')}</p>
  {:else if semSessao && colecao.entradas.length > 0}
    <p class="erro" role="alert">{t(dicio, 'so-com-sessao')} <a href="#/auth">{t(dicio, 'entrar-tidal')}</a></p>
  {/if}

  {#if (colecao.carregando || preparando) && colecao.entradas.length === 0}
    <Esqueleto variante="grade" rotulo={t(dicio, 'biblioteca.recentes.esqueleto')} quantidade={8} />
  {:else if colecao.erro && !semSessao}
    <Falha
      mensagem={colecao.erro}
      offline={colecao.offline}
      aoTentarDeNovo={() => void colecao.carregarPrimeira()}
    />
  {:else if colecao.entradas.length === 0}
    {#if colecaoSync.estado === 'falha'}
      <Falha
        mensagem={colecaoSync.erro ?? t(dicio, 'biblioteca.sinc.falha')}
        offline={colecaoSync.offline}
        aoTentarDeNovo={() => void tentarSincronizar()}
      />
    {:else}
      <Vazio
        titulo={t(dicio, 'biblioteca.recentes.vazio.titulo')}
        corpo={t(dicio, 'biblioteca.recentes.vazio.corpo')}
      />
    {/if}
  {:else}
    {#if erroFila}
      <p class="erro" role="alert">{erroFila}</p>
    {/if}
    <div class="grade" aria-label={t(dicio, 'biblioteca.recentes.lista.rotulo')}>
      {#each colecao.entradas as entrada (entrada.album.id)}
        {@const data = dataDoAlbumRecente(entrada)}
        {@const curtiu = rotuloDasCurtidas(entrada, dicio, idioma)}
        <article class="recente">
          <Cartao
            titulo={rotuloDeTitulo(entrada.album.id, entrada.album.title)}
            subtitulo={entrada.album.subtitle}
            imagemId={entrada.album.imageId}
            images={MOLDE_DE_CAPA_LOCAL}
            tipo="album"
            artistaId={entrada.album.artistId}
            explicito={entrada.album.explicit}
            aoAbrir={() => abrir(entrada)}
            aoAbrirArtista={entrada.album.artistId
              ? () => {
                  location.hash = `#/detail/${encodeURIComponent(entrada.album.artistId!)}?tipo=artist`;
                }
              : null}
            aoTocar={() => void ouvir(entrada, 'ordem')}
            ocupado={ocupadoId === entrada.album.id}
          />
          <p class="selos">
            {#if entrada.albumSaved}
              <span class="selo" data-selo="salvo">{rotuloDoAlbumRecente(entrada, dicio, idioma)}</span>
            {/if}
            {#if curtiu}
              <span class="selo" data-selo="curtidas">{curtiu}</span>
            {/if}
          </p>
          <p class="selo-data">
            <time datetime={data}>{textoDaData(data, dicio, idioma)}</time>
          </p>
        </article>
      {/each}
    </div>

    {#if colecao.temMais}
      <div class="mais">
        <Botao desabilitado={colecao.carregandoMais} aoClicar={() => void colecao.carregarMais()}>
          {colecao.carregandoMais ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
        </Botao>
      </div>
    {/if}
  {/if}
</section>

<style>
  .rota {
    container: painel-colecao / inline-size;
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }


  .cabecalho-colecao {
    display: block flex;
    flex-wrap: wrap;
    align-items: end;
    justify-content: space-between;
    gap: var(--tl-space-md) var(--tl-space-lg);
    min-inline-size: 0;
  }

  .titulos {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo-colecao {
    font-size: var(--tl-type-heading-size);
    font-weight: var(--tl-type-heading-weight);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    text-wrap: balance;
  }

  .titulo-colecao:focus-visible {
    outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
    outline-offset: var(--tl-size-focus-offset);
    border-radius: var(--tl-radius-sm);
  }

  .total {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .sincronizacao {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }

  .erro a {
    color: var(--tl-color-text-primary);
    text-decoration: underline;
    text-underline-offset: var(--tl-space-xxs);

    &:hover {
      color: var(--tl-color-accent);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .convite {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    padding: var(--tl-space-xl);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-xl);
    background-color: var(--tl-color-surface);
  }

  .convite-chamada {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .convite-corpo {
    display: block grid;
    justify-items: start;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .convite-titulo {
    max-inline-size: 24ch;
    text-wrap: balance;
  }

  .convite-texto {
    max-inline-size: 60ch;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .convite-acao {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-lg);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-text-primary);
    color: var(--tl-color-background);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    text-wrap: pretty;

    &:hover {
      background-color: color-mix(
        in oklab,
        var(--tl-color-text-primary) 84%,
        var(--tl-color-text-secondary)
      );
    }
  }

  @media (pointer: coarse) {
    .convite-acao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;

    @container painel-colecao (width <= 30rem) { /* token-pendente: limiar da grade estreita, pedir token ao talune-design */
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: var(--tl-space-sm);
    }
  }

  .recente {
    display: block grid;
    align-content: start;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .selos {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-xs);
  }

  .selo {
    justify-self: start;
    display: inline flex;
    align-items: center;
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-xs);
    border-radius: var(--tl-radius-pill);
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .selo[data-selo='salvo'] {
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-secondary);
  }

  .selo[data-selo='curtidas'] {
    background-color: var(--tl-color-accent-tint);
    border: var(--tl-size-hairline) solid color-mix(in oklab, var(--tl-color-accent) 50%, transparent);
    color: var(--tl-color-accent);
  }

  .selo-data {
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
