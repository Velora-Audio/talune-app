<script module lang="ts">
  import { catalogAlbum, catalogArtist, catalogPlaylist, queuePlay, queueTrack } from '../lib/ipc/commands';
  import { formatarDuracaoTotal } from '../components/comum/CabecalhoAlbum.svelte';
  import { origemDaColecao, origemDaSecao } from '../lib/tocador/origem';
  import type {
    CatalogDetailPage,
    CatalogDetailSection,
    CatalogDetailItem,
    CatalogItemType,
  } from '../lib/ipc/types';

  export interface EstadoDetalhe {
    carregando: boolean;
    id: string | null;
    tipo: string | null;
    pagina: CatalogDetailPage | null;
    erro: string | null;
  }

  export function descreverErroDetalhe(erro: unknown): string {
    if (typeof erro === 'object' && erro !== null) {
      const mensagem = (erro as { message?: unknown }).message;
      if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
        return mensagem;
      }
    }
    return 'Não foi possível carregar as informações do catálogo.';
  }

  export function coletarFaixas(secoes: CatalogDetailSection[]): CatalogDetailItem[] {
    const secaoFaixas = secoes.find((s) => s.kind === 'tracks' || s.kind === 'top_tracks');
    if (secaoFaixas) {
      return secaoFaixas.items.filter((item) => item.type === 'track');
    }
    return [];
  }
</script>

<script lang="ts">
  import { router } from 'svelte-spa-router';
  import { recargaDeCapas } from '../lib/ipc/recargaDeCapas.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import CabecalhoColunas from '../components/comum/CabecalhoColunas.svelte';
  import CabecalhoAlbum from '../components/comum/CabecalhoAlbum.svelte';
  import CabecalhoArtista from '../components/comum/CabecalhoArtista.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import GradePaginada, { type ItemTrilho, destinoFaixaNoAlbum } from '../components/comum/GradePaginada.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import {
    ehSecaoDeDiscografia,
    formatarDataLancamento,
    lancamentoRecente,
    rotaDaSecao,
  } from '../lib/discografia';

  let { params }: { params?: { id?: string } } = $props();

  const tocador = getTocador();

  let estado = $state<EstadoDetalhe>({
    carregando: true,
    id: null,
    tipo: null,
    pagina: null,
    erro: null,
  });

  let pedidoAtual = 0;
  let selecionada: string | null = $state(null);

  const rotaId = $derived(params?.id?.trim() ?? '');
  const tipo = $derived(new URLSearchParams(router.querystring ?? '').get('tipo'));
  const faixaId = $derived(new URLSearchParams(router.querystring ?? '').get('faixa'));
  const rotaTipo = $derived(tipo);

  const itemPrincipal = $derived(estado.pagina?.item ?? null);
  const origemDaPagina = $derived.by(() => {
    const item = itemPrincipal;
    if (item === null) return null;
    if (item.type !== 'album' && item.type !== 'artist' && item.type !== 'playlist') return null;
    return origemDaColecao(item.type, item.id, item.title);
  });
  const secoes = $derived(estado.pagina?.sections ?? []);
  const imagens = $derived(estado.pagina?.images ?? null);

  const ehArtista = $derived(
    itemPrincipal?.type === 'artist' ||
    rotaTipo === 'artist' ||
    secoes.some((s) => s.kind === 'top_tracks'),
  );

  const ehPlaylist = $derived(
    itemPrincipal?.type === 'playlist' ||
    rotaTipo === 'playlist' ||
    rotaTipo === 'radio' ||
    rotaTipo === 'discovery',
  );

  const ehAlbum = $derived(!ehArtista && !ehPlaylist);

  const secaoFaixas = $derived(
    secoes.find((s) => s.kind === 'tracks' || s.kind === 'top_tracks') ?? null,
  );

  const faixas = $derived(secaoFaixas?.items ?? []);
  const faixasExibidas = $derived(
    ehArtista && !faixaId ? faixas.slice(0, 5) : faixas,
  );

  const lancamento = $derived(ehArtista ? lancamentoRecente(secoes) : null);
  const dataDoLancamento = $derived(formatarDataLancamento(lancamento?.releaseDate));

  const secoesExtras = $derived(
    secoes.filter((s) => s.id !== secaoFaixas?.id && s.items.length > 0),
  );

  async function carregar(recarga = false): Promise<void> {
    if (!rotaId) {
      estado.carregando = false;
      estado.pagina = null;
      estado.erro = 'Identificador não fornecido.';
      return;
    }

    const pedido = ++pedidoAtual;
    if (!recarga) {
      estado.carregando = true;
      estado.erro = null;
      estado.id = rotaId;
      estado.tipo = rotaTipo;
      selecionada = null;
    }

    try {
      let resultado: CatalogDetailPage;
      if (rotaTipo === 'artist') {
        resultado = await catalogArtist(rotaId);
      } else if (rotaTipo === 'album') {
        resultado = await catalogAlbum(rotaId);
      } else if (rotaTipo === 'playlist') {
        resultado = await catalogPlaylist(rotaId);
      } else {
        try {
          resultado = await catalogAlbum(rotaId);
        } catch {
          try {
            resultado = await catalogArtist(rotaId);
          } catch {
            resultado = await catalogPlaylist(rotaId);
          }
        }
      }

      if (pedido === pedidoAtual) {
        estado.pagina = resultado;
        estado.carregando = false;
      }
    } catch (erro) {
      if (pedido === pedidoAtual && !recarga) {
        estado.pagina = null;
        estado.erro = descreverErroDetalhe(erro);
        estado.carregando = false;
      }
    }
  }

  async function tocarCartao(item: ItemTrilho, secaoTitulo = ''): Promise<void> {
    try {
      if (item.tipo === 'track') {
        await queueTrack(item.id);
        const origem = secaoTitulo.trim() === '' ? null : origemDaSecao(secaoTitulo);
        await queuePlay(item.id, origem);
        await tocador.atualizar();
        return;
      }
      const pagina =
        item.tipo === 'artist'
          ? await catalogArtist(item.id)
          : item.tipo === 'playlist'
            ? await catalogPlaylist(item.id)
            : await catalogAlbum(item.id);
      const secaoFaixas = pagina.sections.find((s) => s.kind === 'tracks' || s.kind === 'top_tracks');
      const ids = (secaoFaixas?.items ?? [])
        .filter((f) => f.type === 'track')
        .map((f) => f.id)
        .filter((id) => id.length > 0);
      const origem = origemDaColecao(item.tipo, item.id, item.titulo);
      if (!(await tocador.tocarLista(ids, 0, origem))) abrirItem(item.id, item.tipo, item.albumId ?? null);
    } catch {
      abrirItem(item.id, item.tipo, item.albumId ?? null);
    }
  }

  async function reproduzirFaixas(lista: CatalogDetailItem[], indiceInicial = 0): Promise<void> {
    const alvo = lista[indiceInicial];
    if (alvo && alvo.id === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      lista.map((f) => f.id),
      indiceInicial,
      origemDaPagina,
    );
  }

  async function embaralharFaixas(lista: CatalogDetailItem[]): Promise<void> {
    await tocador.tocarEmbaralhado(
      lista.map((f) => f.id),
      origemDaPagina,
    );
  }

  function itensDe(secao: CatalogDetailSection): ItemTrilho[] {
    return secao.items.map((item) => ({
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type as CatalogItemType,
      tier: item.qualityTier,
      artistaId: item.artistId ?? null,
      albumId: item.albumId,
      explicito: item.explicit,
    }));
  }

  function abrirItem(itemId: string, itemTipo?: string, albumId?: string | null): void {
    if (itemTipo === 'track' && albumId) {
      location.hash = destinoFaixaNoAlbum(albumId, itemId);
      return;
    }
    const query = itemTipo ? `?tipo=${itemTipo}` : '';
    location.hash = `#/detail/${itemId}${query}`;
  }

  function verTudoDaSecao(secaoId: string): (() => void) | null {
    if (!ehArtista || !ehSecaoDeDiscografia(secaoId)) return null;
    const artistaId = itemPrincipal?.id ?? rotaId;
    return () => {
      location.hash = rotaDaSecao(artistaId, secaoId);
    };
  }

  async function compartilhar(): Promise<void> {
    if (typeof navigator !== 'undefined' && navigator.clipboard) {
      await navigator.clipboard.writeText(location.href).catch(() => {});
    }
  }

  let geracaoDeCapas = recargaDeCapas.geracao;

  $effect(() => {
    if (rotaId) {
      recargaDeCapas.rearmar();
      void carregar();
    }
  });

  $effect(() => {
    const geracao = recargaDeCapas.geracao;
    if (geracao !== geracaoDeCapas) {
      geracaoDeCapas = geracao;
      void carregar(true);
    }
  });

  $effect(() => {
    if (faixaId) {
      selecionada = faixaId;
    }
  });
</script>

<section class="rota" aria-labelledby="detail-title">
  <span id="detail-title" class="tl-visualmente-oculto">
    Detalhe {#if tipo}Tipo recebido: {tipo}{/if}
  </span>
  {#if estado.carregando}
    <div class="esqueleto">
      <p class="tl-visualmente-oculto" role="status">Carregando detalhes</p>
      <div class="esqueleto-cabecalho" aria-hidden="true">
        <span class="esqueleto-capa"></span>
        <div class="esqueleto-linhas">
          <span class="esqueleto-texto-curto"></span>
          <span class="esqueleto-titulo"></span>
          <span class="esqueleto-texto-medio"></span>
        </div>
      </div>
      <div class="esqueleto-faixas" aria-hidden="true">
        {#each [0, 1, 2, 3] as n (n)}
          <span class="esqueleto-linha"></span>
        {/each}
      </div>
    </div>
  {:else if estado.erro}
    <div role="alert">
      <Vazio
        tom="erro"
        titulo="Não foi possível carregar a página"
        corpo={estado.erro}
        acaoRotulo="Tentar de novo"
        aoAcao={() => void carregar()}
      />
    </div>
  {:else if !itemPrincipal && secoes.length === 0}
    <Vazio
      titulo="Item não encontrado"
      corpo="O conteúdo solicitado não foi encontrado no catálogo."
      acaoRotulo="Voltar para a Home"
      aoAcao={() => {
        location.hash = '#/';
      }}
    />
  {:else}
    <div class="conteudo">
      {#if ehArtista}
        <CabecalhoArtista
          nome={itemPrincipal?.title ?? 'Artista'}
          imagemId={itemPrincipal?.imageId}
          images={imagens}
          seguidores={itemPrincipal?.itemCount}
          aoReproduzir={() => reproduzirFaixas(faixas)}
          aoEmbaralhar={() => embaralharFaixas(faixas)}
          aoCompartilhar={compartilhar}
        />
      {:else}
        <CabecalhoAlbum
          titulo={itemPrincipal?.title ?? (ehPlaylist ? 'Playlist' : 'Álbum')}
          artista={itemPrincipal?.subtitle ?? 'Vários Artistas'}
          artistaId={itemPrincipal?.artistId}
          imagemId={itemPrincipal?.imageId}
          videoCoverId={itemPrincipal?.videoCoverId}
          images={imagens}
          releaseDate={itemPrincipal?.releaseDate}
          itemCount={itemPrincipal?.itemCount ?? faixas.length}
          durationMs={itemPrincipal?.durationMs}
          qualityTier={itemPrincipal?.qualityTier ?? faixas.find((f) => f.qualityTier === 'hi_res' || f.qualityTier === 'hi_res_192')?.qualityTier ?? null}
          explicito={itemPrincipal?.explicit}
          aoReproduzir={() => reproduzirFaixas(faixas)}
          aoEmbaralhar={() => embaralharFaixas(faixas)}
        />
      {/if}

      {#if lancamento}
        <section class="lancamento" aria-labelledby="lancamento-titulo">
          <div class="lancamento-cabecalho">
            <h2 id="lancamento-titulo" class="lancamento-selo">Lançamento recente</h2>
            {#if dataDoLancamento}
              <p class="lancamento-data">{dataDoLancamento}</p>
            {/if}
          </div>
          <div class="lancamento-grade">
            <Cartao
              titulo={lancamento.title}
              subtitulo={lancamento.subtitle}
              imagemId={lancamento.imageId}
              images={imagens}
              tipo={lancamento.type}
              tier={lancamento.qualityTier}
              artistaId={lancamento.artistId}
              explicito={lancamento.explicit}
              aoAbrir={() => abrirItem(lancamento.id, lancamento.type)}
            />
          </div>
        </section>
      {/if}

      {#if secaoFaixas && faixas.length > 0}
        <section class="secao-faixas" aria-label={secaoFaixas.title}>
          {#if ehArtista}
            <div class="faixas-topo">
              <h2 class="subtitulo-secao">Músicas mais populares</h2>
              {#if faixas.length > 5}
                <button
                  type="button"
                  class="botao-ver-todas"
                  onclick={() => {
                    location.hash = rotaDaSecao(itemPrincipal?.id ?? rotaId, 'top_tracks');
                  }}
                >
                  Ver todos
                </button>
              {/if}
            </div>
          {/if}

          {#if ehPlaylist}
            <CabecalhoColunas />
          {/if}

          <div class="lista-faixas">
            {#each faixasExibidas as faixa, indice (faixa.id)}
              <LinhaFaixa
                id={faixa.id}
                titulo={faixa.title}
                numero={ehAlbum ? (faixa.trackNumber ?? indice + 1) : null}
                artista={ehArtista ? (itemPrincipal?.title ?? null) : ehPlaylist ? faixa.subtitle : null}
                album={ehArtista ? faixa.subtitle : null}
                imagemId={ehArtista || ehPlaylist ? faixa.imageId : null}
                images={imagens}
                duracaoMs={faixa.durationMs}
                colunas={ehPlaylist || ehArtista}
                tier={faixa.qualityTier}
                artistaId={ehArtista ? (itemPrincipal?.id ?? null) : faixa.artistId}
                explicito={faixa.explicit}
                tocando={tocador.faixaId === faixa.id && tocador.tocando}
                destacada={faixa.id === faixaId}
                selecionada={faixa.id === selecionada}
                aoTocar={() => reproduzirFaixas(faixas, indice)}
                aoSelecionar={(id) => {
                  selecionada = id;
                }}
              />
            {/each}
          </div>
        </section>
      {/if}

      {#if !ehArtista && itemPrincipal}
        <div class="rodape-album">
          {#if itemPrincipal.itemCount || faixas.length}
            <p class="resumo-faixas">
              {itemPrincipal.itemCount ?? faixas.length} faixas
              {#if itemPrincipal.durationMs}
                · {formatarDuracaoTotal(itemPrincipal.durationMs)}
              {/if}
            </p>
          {/if}
          <p class="copyright">© {itemPrincipal.releaseDate?.slice(0, 4) ?? new Date().getFullYear()} {itemPrincipal.subtitle ?? 'Talune'}</p>
        </div>
      {/if}

      {#if secoesExtras.length > 0}
        <div class="secoes-adicionais">
          {#each secoesExtras as secao (secao.id)}
            <GradePaginada
              titulo={secao.title}
              subtitulo={secao.subtitle}
              itens={itensDe(secao)}
              images={imagens}
              verTudo={verTudoDaSecao(secao.id)}
              aoAbrirItem={(id, itemTipo, albumId) => abrirItem(id, itemTipo, albumId)}
              aoTocarItem={(item) => void tocarCartao(item, secao.title)}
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
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    max-inline-size: var(--tl-size-content-max);
    margin-inline: auto;
  }

  .conteudo {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .secao-faixas {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .faixas-topo {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  .subtitulo-secao {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-subheading);
    font-weight: var(--tl-type-weight-bold);
  }

  .botao-ver-todas {
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid transparent;
    border-radius: var(--tl-radius-sm);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);

    &:hover {
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .lancamento {
    display: block grid;
    gap: var(--tl-space-sm);
    padding: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface);
  }

  .lancamento-cabecalho {
    display: block flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  .lancamento-selo {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
  }

  .lancamento-data {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .lancamento-grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
  }

  .rodape-album {
    display: block grid;
    gap: var(--tl-space-xs);
    padding-block-start: var(--tl-space-xl);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .copyright {
    color: var(--tl-color-text-muted);
  }

  .lista-faixas {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .secoes-adicionais {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .esqueleto {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .esqueleto-cabecalho {
    display: block grid;
    grid-template-columns: auto 1fr;
    align-items: end;
    gap: var(--tl-space-xl);
  }

  .esqueleto-capa {
    inline-size: clamp(calc(var(--tl-space-xxxl) * 4), 20vi, var(--tl-size-rail));
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-linhas {
    display: block grid;
    gap: var(--tl-space-sm);
  }

  .esqueleto-texto-curto {
    inline-size: calc(var(--tl-space-xxxl) * 2 + var(--tl-space-md));
    block-size: var(--tl-space-md);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-titulo {
    inline-size: min(100%, calc(var(--tl-space-xxxl) * 8));
    block-size: var(--tl-space-xl);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-texto-medio {
    inline-size: min(100%, calc(var(--tl-space-xxxl) * 5 + var(--tl-space-lg)));
    block-size: var(--tl-space-md);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-faixas {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .esqueleto-linha {
    inline-size: 100%;
    block-size: var(--tl-size-track-row);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
  }

  @media (inline-size < 40rem) { /* token-pendente: breakpoint móvel */
    .esqueleto-cabecalho {
      grid-template-columns: 1fr;
      justify-items: center;
    }
  }
</style>
