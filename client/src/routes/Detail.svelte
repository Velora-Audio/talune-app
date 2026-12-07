<script module lang="ts">
  import {
    catalogAlbum,
    catalogAlbumCredits,
    catalogArtist,
    catalogPlaylist,
    playlistDelete,
    playlistUpdate,
    queuePlay,
    queueTrack,
  } from '../lib/ipc/commands';
  import Botao from '../components/comum/Botao.svelte';
  import { formatarDuracaoTotal } from '../components/comum/CabecalhoAlbum.svelte';
  import { engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import { origemDaColecao, origemDaSecao } from '../lib/tocador/origem';
  import type {
    CatalogAlbumReview,
    CatalogCreditContributor,
    CatalogCreditRole,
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
    offline: boolean;
  }

  export function descreverErroDetalhe(erro: unknown): string {
    return mensagemDoErro(erro, 'Não foi possível carregar as informações do catálogo.');
  }

  export function nomesDosCreditos(contribuidores: CatalogCreditContributor[]): string {
    return contribuidores.map((pessoa) => pessoa.name).join(', ');
  }

  export function coletarFaixas(secoes: CatalogDetailSection[]): CatalogDetailItem[] {
    const secaoFaixas = secoes.find((s) => s.kind === 'tracks' || s.kind === 'top_tracks');
    if (secaoFaixas) {
      return secaoFaixas.items.filter((item) => item.type === 'track');
    }
    return [];
  }

  export function ordemAposMover(ids: readonly string[], id: string, delta: -1 | 1): string[] {
    const atual = [...ids];
    const indice = atual.indexOf(id);
    if (indice === -1) return atual;
    const alvo = indice + delta;
    if (alvo < 0 || alvo >= atual.length) return atual;
    const [removido] = atual.splice(indice, 1);
    atual.splice(alvo, 0, removido!);
    return atual;
  }

  export function ordemAposSoltar(ids: readonly string[], arrastada: string, alvo: string): string[] {
    if (arrastada === alvo) return [...ids];
    const atual = ids.filter((id) => id !== arrastada);
    if (atual.length === ids.length) return [...ids];
    const indice = atual.indexOf(alvo);
    if (indice === -1) return [...atual, arrastada];
    atual.splice(indice, 0, arrastada);
    return atual;
  }

  export function idsNumericosParaReordem(ids: readonly string[]): number[] | null {
    const numericos: number[] = [];
    for (const id of ids) {
      const numero = Number(id);
      if (!Number.isSafeInteger(numero) || numero <= 0) return null;
      numericos.push(numero);
    }
    return numericos;
  }
</script>

<script lang="ts">
  import { router } from 'svelte-spa-router';
  import { recargaDeCapas } from '../lib/ipc/recargaDeCapas.svelte';
  import { salvos } from '../lib/salvos.svelte';
  import { urlDaCapa } from '../lib/ipc/capas';
  import { playlistDefinirCapa, playlistReorder } from '../lib/ipc/playlists';
  import {
    TIPO_CARGA,
    analisarCargaArrastada,
    cargaParaTexto,
  } from '../components/nav/PastaArvore.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import CabecalhoColunas from '../components/comum/CabecalhoColunas.svelte';
  import CabecalhoAlbum from '../components/comum/CabecalhoAlbum.svelte';
  import CabecalhoArtista from '../components/comum/CabecalhoArtista.svelte';
  import DialogoCapa from '../components/comum/DialogoCapa.svelte';
  import ModalCompartilhar from '../components/comum/ModalCompartilhar.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import GradePaginada, { type ItemTrilho, destinoFaixaNoAlbum } from '../components/comum/GradePaginada.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import VerTudo from '../components/comum/VerTudo.svelte';
  import {
    SECAO_LANCAMENTO_RECENTE,
    anoDoLancamento,
    ehSecaoDeDiscografia,
    formatarDataLancamento,
    rotaDaSecao,
    secaoLancamento,
  } from '../lib/discografia';
  import LancamentoDestaque from '../components/artista/LancamentoDestaque.svelte';
  import FaixaPopular from '../components/artista/FaixaPopular.svelte';
  import { dicionarioAtivo, formatarNumero, idiomaAtual, plural, t } from '../lib/i18n/index';

  let { params }: { params?: { id?: string } } = $props();

  const tocador = getTocador();

  const dicio = $derived(dicionarioAtivo());
  const localidade = $derived(idiomaAtual.atual);

  let estado = $state<EstadoDetalhe>({
    carregando: true,
    id: null,
    tipo: null,
    pagina: null,
    erro: null,
    offline: false,
  });

  let pedidoAtual = 0;
  let selecionada: string | null = $state(null);
  let ordemLocal = $state<string[] | null>(null);
  let reordenando = $state(false);
  let erroReordem = $state<string | null>(null);
  let alvoReordem = $state<string | null>(null);
  let capaAberta = $state(false);
  let capaOcupada = $state(false);
  let capaErro = $state<string | null>(null);
  let compartilharAberto = $state(false);
  let textoLink = $state('');
  let creditos = $state<{ review: CatalogAlbumReview | null; roles: CatalogCreditRole[] }>({
    review: null,
    roles: [],
  });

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
  const faixasOrdenadas = $derived.by(() => {
    if (!ordemLocal || !ehPlaylist) return faixas;
    const porId = new Map(faixas.map((faixa) => [faixa.id, faixa]));
    const ordenadas = ordemLocal.flatMap((id) => {
      const faixa = porId.get(id);
      return faixa ? [faixa] : [];
    });
    for (const faixa of faixas) {
      if (!ordemLocal.includes(faixa.id)) ordenadas.push(faixa);
    }
    return ordenadas;
  });
  const faixasExibidas = $derived(
    ehArtista && !faixaId ? faixasOrdenadas.slice(0, 5) : faixasOrdenadas,
  );

  const totalFaixas = $derived(itemPrincipal?.itemCount ?? faixas.length);
  const faixasRotulo = $derived(
    plural(
      totalFaixas,
      t(dicio, 'detalhe.faixa.uma', { n: formatarNumero(totalFaixas, localidade) }),
      t(dicio, 'detalhe.faixa.outras', { n: formatarNumero(totalFaixas, localidade) }),
      localidade,
    ),
  );
  const resumoFaixas = $derived(
    itemPrincipal?.durationMs
      ? t(dicio, 'detalhe.resumo', {
          faixas: faixasRotulo,
          duracao: formatarDuracaoTotal(itemPrincipal.durationMs) ?? '',
        })
      : t(dicio, 'detalhe.resumo.sem-duracao', { faixas: faixasRotulo }),
  );
  const anoCopyright = $derived(
    itemPrincipal?.releaseDate?.slice(0, 4) ?? String(new Date().getFullYear()),
  );
  const nomeCopyright = $derived(itemPrincipal?.subtitle ?? 'Talune');

  const artistaDoCabecalho = $derived(
    ehPlaylist
      ? (itemPrincipal?.subtitle ?? '')
      : (itemPrincipal?.subtitle ?? t(dicio, 'detalhe.varios-artistas')),
  );

  const idDaPlaylist = $derived(
    ehPlaylist ? (itemPrincipal?.id ?? (rotaTipo === 'playlist' ? rotaId : null)) : null,
  );
  const playlistSalva = $derived(
    idDaPlaylist === null ? false : salvos.estado('playlist', idDaPlaylist, itemPrincipal?.saved ?? false),
  );
  const playlistPendente = $derived(
    idDaPlaylist === null ? true : salvos.pendente('playlist', idDaPlaylist),
  );
  let tentativasSalvar = $state(0);
  let tentativasSeguir = $state(0);
  const exigeLoginSalvar = $derived(tentativasSalvar > 0 && salvos.codigo === 'unauthorized');
  const falhaSalvar = $derived(
    tentativasSalvar > 0 && !exigeLoginSalvar ? salvos.erro : null,
  );
  const motivoSalvar = $derived(playlistPendente ? t(dicio, 'detalhe.salvando') : null);

  async function alternarPlaylist(): Promise<void> {
    if (idDaPlaylist === null) return;
    tentativasSalvar += 1;
    await salvos.alternar('playlist', idDaPlaylist, itemPrincipal?.saved ?? false);
  }

  let editandoPlaylist = $state(false);
  let nomeEditado = $state('');
  let erroEdicao = $state<string | null>(null);
  let editandoOcupado = $state(false);

  async function renomearPlaylist(): Promise<void> {
    const nome = nomeEditado.trim();
    if (idDaPlaylist === null || !nome || editandoOcupado) return;
    editandoOcupado = true;
    erroEdicao = null;
    try {
      await playlistUpdate(idDaPlaylist, '', nome);
      editandoPlaylist = false;
      window.location.reload();
    } catch {
      erroEdicao = 'Não foi possível renomear (a playlist pode não ser sua).';
    } finally {
      editandoOcupado = false;
    }
  }

  async function apagarPlaylist(): Promise<void> {
    if (idDaPlaylist === null || editandoOcupado) return;
    editandoOcupado = true;
    erroEdicao = null;
    try {
      await playlistDelete(idDaPlaylist, '');
      window.location.hash = '#/library';
    } catch {
      erroEdicao = 'Não foi possível apagar (a playlist pode não ser sua).';
    } finally {
      editandoOcupado = false;
    }
  }

  const lancamento = $derived(ehArtista ? secaoLancamento(secoes) : null);
  const dataDoLancamento = $derived(formatarDataLancamento(lancamento?.releaseDate));
  const tipoDoLancamento = $derived(rotuloDoTipo(lancamento?.type));

  const bioDoArtista = $derived(
    ehArtista ? (itemPrincipal?.description?.trim() || null) : null,
  );

  const secoesExtras = $derived(
    secoes.filter(
      (s) =>
        s.id !== secaoFaixas?.id &&
        s.id !== SECAO_LANCAMENTO_RECENTE &&
        s.kind !== SECAO_LANCAMENTO_RECENTE &&
        s.items.length > 0,
    ),
  );

  async function carregar(recarga = false): Promise<void> {
    if (!rotaId) {
      estado.carregando = false;
      estado.pagina = null;
      estado.erro = t(dicio, 'detalhe.sem-id');
      estado.offline = false;
      return;
    }

    const pedido = ++pedidoAtual;
    if (!recarga) {
      estado.carregando = true;
      estado.erro = null;
      estado.offline = false;
      estado.id = rotaId;
      estado.tipo = rotaTipo;
      selecionada = null;
      ordemLocal = null;
      erroReordem = null;
      tentativasSalvar = 0;
      tentativasSeguir = 0;
      creditos = { review: null, roles: [] };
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
        void carregarCreditos(pedido, resultado);
      }
    } catch (erro) {
      if (pedido === pedidoAtual && !recarga) {
        estado.pagina = null;
        estado.erro = descreverErroDetalhe(erro);
        estado.offline = engineIndisponivel(erro, estado.erro);
        estado.carregando = false;
      }
    }
  }

  async function carregarCreditos(pedido: number, pagina: CatalogDetailPage): Promise<void> {
    const item = pagina.item;
    if (item?.type !== 'album') return;
    try {
      const resposta = await catalogAlbumCredits(item.id);
      if (pedido === pedidoAtual) {
        creditos = { review: resposta.review, roles: resposta.roles };
      }
    } catch {
      // Sem créditos: as seções somem e a página segue igual.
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

  const idDoArtista = $derived(
    ehArtista ? (itemPrincipal?.id ?? (rotaId === '' ? null : rotaId)) : null,
  );
  const artistaSalvo = $derived(
    idDoArtista === null ? false : salvos.estado('artist', idDoArtista, itemPrincipal?.saved ?? false),
  );
  const artistaPendente = $derived(
    idDoArtista === null ? true : salvos.pendente('artist', idDoArtista),
  );
  const exigeLoginSeguir = $derived(tentativasSeguir > 0 && salvos.codigo === 'unauthorized');
  const falhaSeguir = $derived(
    tentativasSeguir > 0 && !exigeLoginSeguir ? salvos.erro : null,
  );

  async function alternarArtista(): Promise<void> {
    if (idDoArtista === null) return;
    tentativasSeguir += 1;
    await salvos.alternar('artist', idDoArtista, itemPrincipal?.saved ?? false);
  }

  async function embaralharArtista(): Promise<void> {
    if (idDoArtista === null) {
      await embaralharFaixas(faixas);
      return;
    }
    await tocador.tocarArtistaEmbaralhado(idDoArtista);
  }

  function itensDe(secao: CatalogDetailSection): ItemTrilho[] {
    return secao.items.map((item) => ({
      id: item.id,
      titulo: item.title,
      subtitulo: item.subtitle,
      imagemId: item.imageId,
      tipo: item.type as CatalogItemType,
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

  function rotuloDoTipo(itemTipo: string | null | undefined): string | null {
    if (itemTipo === 'album') return t(dicio, 'detalhe.tipo.album');
    if (itemTipo === 'playlist') return t(dicio, 'detalhe.tipo.playlist');
    if (itemTipo === 'track') return t(dicio, 'detalhe.tipo.faixa');
    return null;
  }

  function metaDaFaixa(faixa: CatalogDetailItem): string | null {
    const partes = [faixa.subtitle?.trim(), anoDoLancamento(faixa.releaseDate)].filter(
      (parte): parte is string => Boolean(parte),
    );
    return partes.length > 0 ? partes.join(' · ') : null;
  }

  function abrirAlbumDaFaixa(faixa: CatalogDetailItem): void {
    if (faixa.albumId) abrirItem(faixa.albumId, 'album');
  }

  function verTudoDaSecao(secaoId: string): string | null {
    if (!ehArtista || !ehSecaoDeDiscografia(secaoId)) return null;
    return rotaDaSecao(itemPrincipal?.id ?? rotaId, secaoId);
  }

  function compartilhar(): void {
    textoLink = location.href;
    compartilharAberto = true;
  }

  function idsDaOrdemAtual(): string[] {
    return faixasOrdenadas.map((faixa) => faixa.id);
  }

  async function aplicarReordem(novaOrdem: string[]): Promise<void> {
    if (idDaPlaylist === null || reordenando) return;
    const numericos = idsNumericosParaReordem(novaOrdem);
    if (numericos === null) {
      erroReordem = t(dicio, 'playlist.reordem.erro');
      return;
    }
    reordenando = true;
    erroReordem = null;
    try {
      await playlistReorder(idDaPlaylist, '', numericos);
      ordemLocal = novaOrdem;
    } catch {
      erroReordem = t(dicio, 'playlist.reordem.erro');
    } finally {
      reordenando = false;
    }
  }

  function moverFaixa(id: string, delta: -1 | 1): void {
    void aplicarReordem(ordemAposMover(idsDaOrdemAtual(), id, delta));
  }

  function arrastarFaixa(evento: DragEvent, id: string): void {
    evento.dataTransfer?.setData(TIPO_CARGA, cargaParaTexto({ tipo: 'reordem', id }));
    if (evento.dataTransfer) evento.dataTransfer.effectAllowed = 'move';
  }

  function soltarFaixa(evento: DragEvent, alvoId: string): void {
    evento.preventDefault();
    alvoReordem = null;
    const texto = evento.dataTransfer?.getData(TIPO_CARGA) ?? null;
    const carga = analisarCargaArrastada(texto);
    if (carga?.tipo !== 'reordem' || carga.id === alvoId) return;
    void aplicarReordem(ordemAposSoltar(idsDaOrdemAtual(), carga.id, alvoId));
  }

  async function salvarCapa(base64: string, contentType: string): Promise<void> {
    if (idDaPlaylist === null) return;
    capaOcupada = true;
    capaErro = null;
    try {
      await playlistDefinirCapa(idDaPlaylist, '', base64, contentType);
      capaAberta = false;
      void carregar(true);
    } catch {
      capaErro = t(dicio, 'playlist.capa.erro');
    } finally {
      capaOcupada = false;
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
    {t(dicio, 'detalhe.titulo')}{#if tipo} {t(dicio, 'detalhe.tipo-recebido', { tipo })}{/if}
  </span>
  {#if estado.carregando}
    <Esqueleto variante="detalhe" rotulo={t(dicio, 'detalhe.carregando')} quantidade={4} />
  {:else if estado.erro}
    <Falha
      mensagem={estado.erro}
      offline={estado.offline}
      aoTentarDeNovo={() => void carregar()}
    />
  {:else if !itemPrincipal && secoes.length === 0}
    <Vazio
      titulo={t(dicio, 'detalhe.nao-encontrado.titulo')}
      corpo={t(dicio, 'detalhe.nao-encontrado.corpo')}
      acaoRotulo={t(dicio, 'detalhe.nao-encontrado.acao')}
      aoAcao={() => {
        location.hash = '#/';
      }}
    />
  {:else}
    <div class="conteudo">
      {#if ehArtista}
        <CabecalhoArtista
          nome={itemPrincipal?.title ?? t(dicio, 'detalhe.artista')}
          imagemId={itemPrincipal?.imageId}
          images={imagens}
          seguidores={itemPrincipal?.itemCount}
          aoReproduzir={() => reproduzirFaixas(faixas)}
          aoEmbaralhar={embaralharArtista}
          aoSeguir={alternarArtista}
          seguindo={artistaSalvo}
          seguirDesabilitado={artistaPendente || idDoArtista === null}
          aoCompartilhar={compartilhar}
          compartilharAberto={compartilharAberto}
          linkCompartilhar={textoLink}
          aoFecharCompartilhar={() => {
            compartilharAberto = false;
          }}
        />
      {:else}
        <CabecalhoAlbum
          titulo={itemPrincipal?.title ?? (ehPlaylist ? t(dicio, 'detalhe.playlist') : t(dicio, 'detalhe.album'))}
          artista={artistaDoCabecalho}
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
          aoFavoritar={ehPlaylist && idDaPlaylist !== null ? alternarPlaylist : null}
          favoritado={ehPlaylist && playlistSalva}
          favoritarDesabilitado={ehPlaylist && (playlistPendente || idDaPlaylist === null)}
          favoritarMotivo={ehPlaylist ? motivoSalvar : null}
        />
      {/if}

      {#if ehPlaylist && idDaPlaylist !== null}
        <div class="edicao-playlist">
          {#if editandoPlaylist}
            <input
              type="text"
              bind:value={nomeEditado}
              placeholder={itemPrincipal?.title ?? 'Nome da playlist'}
              disabled={editandoOcupado}
            />
            <Botao desabilitado={editandoOcupado} aoClicar={() => void renomearPlaylist()}>
              Salvar nome
            </Botao>
            <Botao
              desabilitado={editandoOcupado}
              aoClicar={() => (editandoPlaylist = false)}
            >
              Cancelar
            </Botao>
          {:else}
            <Botao
              desabilitado={editandoOcupado}
              aoClicar={() => {
                nomeEditado = itemPrincipal?.title ?? '';
                editandoPlaylist = true;
              }}
            >
              Renomear
            </Botao>
            <Botao desabilitado={editandoOcupado} aoClicar={() => void apagarPlaylist()}>
              Apagar playlist
            </Botao>
            <Botao
              desabilitado={editandoOcupado}
              aoClicar={() => {
                capaErro = null;
                capaAberta = true;
              }}
            >
              {t(dicio, 'playlist.capa.titulo')}
            </Botao>
            <Botao aoClicar={() => compartilhar()}>
              {t(dicio, 'compartilhar.reserva.titulo')}
            </Botao>
          {/if}
          {#if erroEdicao}
            <p class="erro" role="alert">{erroEdicao}</p>
          {/if}
        </div>
        <DialogoCapa
          aberta={capaAberta}
          imagemAtual={urlDaCapa(imagens, itemPrincipal?.imageId ?? null, 640)}
          ocupado={capaOcupada}
          erro={capaErro}
          aoConfirmar={(base64, contentType) => void salvarCapa(base64, contentType)}
          aoFechar={() => {
            capaAberta = false;
          }}
        />
      {/if}

      {#if ehAlbum}
        <div class="acoes-detalhe">
          <Botao variante="secundario" aoClicar={() => compartilhar()}>
            {t(dicio, 'compartilhar.reserva.titulo')}
          </Botao>
        </div>
      {/if}

      {#if ehPlaylist && idDaPlaylist !== null && (exigeLoginSalvar || falhaSalvar)}
        <p class="aviso-salvar" role="alert">
          {#if exigeLoginSalvar}
            <span>{t(dicio, 'detalhe.salvar.login')}</span>
            <a class="convite-salvar" href="#/auth">{t(dicio, 'detalhe.entrar')}</a>
          {:else}
            <span>{falhaSalvar}</span>
          {/if}
        </p>
      {/if}

      {#if ehArtista && idDoArtista !== null && (exigeLoginSeguir || falhaSeguir)}
        <p class="aviso-salvar" role="alert">
          {#if exigeLoginSeguir}
            <span>{t(dicio, 'detalhe.seguir.login')}</span>
            <a class="convite-salvar" href="#/auth">{t(dicio, 'detalhe.entrar')}</a>
          {:else}
            <span>{falhaSeguir}</span>
          {/if}
        </p>
      {/if}

      {#if ehArtista && (lancamento || (secaoFaixas && faixas.length > 0))}
        <div class="destaques-artista" data-sem-lancamento={lancamento ? undefined : ''}>
          <div class="destaques-grade">
            {#if lancamento}
              <LancamentoDestaque
                titulo={lancamento.title}
                artista={lancamento.subtitle}
                imagemId={lancamento.imageId}
                images={imagens}
                data={dataDoLancamento}
                tipo={tipoDoLancamento}
                aoAbrir={() => abrirItem(lancamento.id, lancamento.type)}
              />
            {/if}

            {#if secaoFaixas && faixas.length > 0}
              <section class="secao-faixas" aria-label={secaoFaixas.title}>
                <div class="faixas-topo">
                  <h2 class="subtitulo-secao">{t(dicio, 'detalhe.populares')}</h2>
                  {#if faixas.length > 5}
                    <VerTudo
                      href={rotaDaSecao(itemPrincipal?.id ?? rotaId, 'top_tracks')}
                      texto={t(dicio, 'detalhe.ver-tudo')}
                      rotulo={t(dicio, 'detalhe.ver-tudo.rotulo')}
                    />
                  {/if}
                </div>

                <div class="faixas-populares">
                  {#each faixasExibidas as faixa, indice (faixa.id)}
                    <FaixaPopular
                      id={faixa.id}
                      titulo={faixa.title}
                      meta={metaDaFaixa(faixa)}
                      imagemId={faixa.imageId}
                      images={imagens}
                      tocando={tocador.faixaId === faixa.id && tocador.tocando}
                      selecionada={faixa.id === selecionada}
                      destacada={faixa.id === faixaId}
                      explicito={faixa.explicit}
                      aoTocar={() => reproduzirFaixas(faixas, indice)}
                      aoSelecionar={() => {
                        selecionada = faixa.id;
                      }}
                      aoAbrirAlbum={faixa.albumId ? () => abrirAlbumDaFaixa(faixa) : null}
                    />
                  {/each}
                </div>
              </section>
            {/if}
          </div>
        </div>
      {:else if secaoFaixas && faixas.length > 0}
        <section class="secao-faixas" aria-label={secaoFaixas.title}>
          {#if ehPlaylist}
            <CabecalhoColunas />
          {/if}
          {#if ehPlaylist && erroReordem}
            <p class="erro" role="alert">{erroReordem}</p>
          {/if}

          <div class="lista-faixas">
            {#each faixasExibidas as faixa, indice (faixa.id)}
              {#if ehPlaylist}
                <div
                  class="linha-reordem"
                  role="group"
                  aria-label={faixa.title}
                  data-alvo={alvoReordem === faixa.id ? '' : undefined}
                  draggable="true"
                  ondragstart={(evento) => arrastarFaixa(evento, faixa.id)}
                  ondragover={(evento) => {
                    evento.preventDefault();
                    alvoReordem = faixa.id;
                  }}
                  ondragleave={() => {
                    if (alvoReordem === faixa.id) alvoReordem = null;
                  }}
                  ondrop={(evento) => soltarFaixa(evento, faixa.id)}
                >
                  <div class="grips" role="group" aria-label={faixa.title}>
                    <button
                      type="button"
                      class="grip"
                      aria-label={t(dicio, 'playlist.reordem.subir', { titulo: faixa.title })}
                      disabled={reordenando || indice === 0}
                      onclick={() => moverFaixa(faixa.id, -1)}
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      class="grip"
                      aria-label={t(dicio, 'playlist.reordem.descer', { titulo: faixa.title })}
                      disabled={reordenando || indice === faixasExibidas.length - 1}
                      onclick={() => moverFaixa(faixa.id, 1)}
                    >
                      ↓
                    </button>
                  </div>
                  <LinhaFaixa
                    id={faixa.id}
                    titulo={faixa.title}
                    numero={null}
                    artista={faixa.subtitle}
                    album={null}
                    imagemId={faixa.imageId}
                    images={imagens}
                    duracaoMs={faixa.durationMs}
                    colunas={ehPlaylist}
                    tier={faixa.qualityTier}
                    artistaId={faixa.artistId}
                    explicito={faixa.explicit}
                    tocando={tocador.faixaId === faixa.id && tocador.tocando}
                    destacada={faixa.id === faixaId}
                    selecionada={faixa.id === selecionada}
                    aoTocar={() => reproduzirFaixas(faixasExibidas, indice)}
                    aoSelecionar={(id) => {
                      selecionada = id;
                    }}
                  />
                </div>
              {:else}
                <LinhaFaixa
                  id={faixa.id}
                  titulo={faixa.title}
                  numero={ehAlbum ? (faixa.trackNumber ?? indice + 1) : null}
                  artista={ehPlaylist ? faixa.subtitle : null}
                  album={null}
                  imagemId={ehPlaylist ? faixa.imageId : null}
                  images={imagens}
                  duracaoMs={faixa.durationMs}
                  colunas={ehPlaylist}
                  tier={faixa.qualityTier}
                  artistaId={faixa.artistId}
                  explicito={faixa.explicit}
                  tocando={tocador.faixaId === faixa.id && tocador.tocando}
                  destacada={faixa.id === faixaId}
                  selecionada={faixa.id === selecionada}
                  aoTocar={() => reproduzirFaixas(faixas, indice)}
                  aoSelecionar={(id) => {
                    selecionada = id;
                  }}
                />
              {/if}
            {/each}
          </div>
        </section>
      {/if}

      {#if !ehArtista && itemPrincipal}
        <div class="rodape-album">
          {#if itemPrincipal.itemCount || faixas.length}
            <p class="resumo-faixas">{resumoFaixas}</p>
          {/if}
          {#if ehAlbum}
            <p class="copyright">{t(dicio, 'detalhe.copyright', { ano: anoCopyright, nome: nomeCopyright })}</p>
          {/if}
        </div>
      {/if}

      {#if ehAlbum && creditos.review}
        <section class="secao-editorial" aria-label={t(dicio, 'detalhe.resenha.titulo')}>
          <h2 class="subtitulo-secao">{t(dicio, 'detalhe.resenha.titulo')}</h2>
          <p class="texto-editorial">{creditos.review.text}</p>
          <p class="fonte-editorial">
            {t(dicio, 'detalhe.resenha.fonte', { fonte: creditos.review.source })}
          </p>
        </section>
      {/if}

      {#if ehAlbum && creditos.roles.length > 0}
        <section class="secao-editorial" aria-label={t(dicio, 'detalhe.creditos.titulo')}>
          <h2 class="subtitulo-secao">{t(dicio, 'detalhe.creditos.titulo')}</h2>
          <dl class="creditos">
            {#each creditos.roles as papel (papel.role)}
              <div class="credito">
                <dt class="papel">{papel.role}</dt>
                <dd class="nomes">{nomesDosCreditos(papel.contributors)}</dd>
              </div>
            {/each}
          </dl>
          <VerTudo
            href={`#/creditos/${encodeURIComponent(itemPrincipal?.id ?? rotaId)}`}
            texto={t(dicio, 'detalhe.ver-tudo')}
            rotulo={t(dicio, 'detalhe.ver-tudo.rotulo')}
          />
        </section>
      {/if}

      {#if ehArtista && bioDoArtista}
        <section class="secao-editorial" aria-label={t(dicio, 'detalhe.bio.titulo')}>
          <h2 class="subtitulo-secao">{t(dicio, 'detalhe.bio.titulo')}</h2>
          <p class="texto-editorial">{bioDoArtista}</p>
        </section>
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

      {#if compartilharAberto && !ehArtista}
        <ModalCompartilhar
          link={textoLink}
          embed={`<iframe src="${textoLink}"></iframe>`}
          aberto={compartilharAberto}
          aoFechar={() => {
            compartilharAberto = false;
          }}
        />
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

  .secao-editorial {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .texto-editorial {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-size);
    line-height: var(--tl-type-body-line-height);
    max-inline-size: 70ch;
  }

  .fonte-editorial {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
  }

  .creditos {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    min-inline-size: 0;
  }

  .credito {
    display: block grid;
    grid-template-columns: max-content minmax(0, 1fr);
    align-items: baseline;
    gap: var(--tl-space-md);
  }

  .papel {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
  }

  .nomes {
    margin: 0;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-size);
  }

  .aviso-salvar {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
  }

  .convite-salvar {
    color: var(--tl-color-accent);
  }

  .faixas-topo {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  .subtitulo-secao {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-subheading-size);
    font-weight: var(--tl-type-subheading-weight);
    line-height: var(--tl-type-subheading-line-height);
    letter-spacing: var(--tl-type-subheading-tracking);
  }

  .destaques-artista {
    container-type: inline-size;
    min-inline-size: 0;
  }

  .destaques-grade {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    align-items: start;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .destaques-artista[data-sem-lancamento] .destaques-grade {
    grid-template-columns: minmax(0, 1fr);
  }

  .faixas-populares {
    display: block grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: var(--tl-space-lg);
    min-inline-size: 0;
  }

  @container (inline-size < 48rem) { /* token-pendente: breakpoint de empilhamento */
    .destaques-grade {
      grid-template-columns: minmax(0, 1fr);
    }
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
  .edicao-playlist {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-page);
  }

  .edicao-playlist input {
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
  }

  .acoes-detalhe {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
  }

  .linha-reordem {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
    border-radius: var(--tl-radius-md);

    &[data-alvo] {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-ring) * -1);
      background-color: var(--tl-color-surface-raised);
    }
  }

  .grips {
    display: block grid;
    gap: var(--tl-space-xxs);
    flex: none;
  }

  .grip {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);

    &:hover {
      color: var(--tl-color-text-primary);
    }

    &:disabled {
      opacity: 0.4;
    }
  }

</style>
