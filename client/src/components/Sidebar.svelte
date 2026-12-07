<script module lang="ts">
  import type { EntradaMenu } from './comum/MenuContexto.svelte';
  import type { Dicionario } from '../lib/i18n/dicionario';
  import { t as traduzir } from '../lib/i18n/dicionario';
  import type { Pasta } from '../lib/ipc/pastas';
  import {
    analisarCargaArrastada,
    cargaParaTexto,
    idFaixaNumerico,
    type CargaArrastada,
  } from './nav/PastaArvore.svelte';

  export type { CargaArrastada };
  export { analisarCargaArrastada, cargaParaTexto };

  export interface ItemPlaylist {
    id: string;
    rotulo: string;
    rota: string;
    imageId?: string | null;
    requiresSession?: boolean;
  }

  export function itemVisivel(item: { requiresSession?: boolean }, logada: boolean): boolean {
    return logada || item.requiresSession !== true;
  }

  export function precisaEntrar(
    itens: readonly { requiresSession?: boolean }[],
    logada: boolean,
  ): boolean {
    return !logada && itens.some((item) => item.requiresSession === true);
  }

  export function contagemVisivel(contagem: number | null | undefined): contagem is number {
    return typeof contagem === 'number' && Number.isFinite(contagem);
  }

  export interface DepsPasta {
    criar: (nome: string) => Promise<{ folder: Pasta }>;
    mover: (playlistId: string, folderId: string | null) => Promise<unknown>;
    apagar: (id: string) => Promise<unknown>;
  }

  // Sem renomear no dispatch: cria a nova, move as playlists e apaga a antiga.
  export async function renomearPasta(
    deps: DepsPasta,
    pasta: Pasta,
    novoNome: string,
  ): Promise<void> {
    const nome = novoNome.trim();
    if (nome === '' || nome === pasta.name) return;
    const criada = await deps.criar(nome);
    for (const playlistId of pasta.playlistIds) {
      await deps.mover(playlistId, criada.folder.id);
    }
    await deps.apagar(pasta.id);
  }

  export function entradasMenuPastas(pastas: readonly Pasta[], dicio: Dicionario): EntradaMenu[] {
    return [
      { tipo: 'item', id: 'pasta:', rotulo: traduzir(dicio, 'pastas.sem-pasta') },
      { tipo: 'separador', id: 'sep-pastas' },
      ...pastas.map((pasta): EntradaMenu => ({ tipo: 'item', id: `pasta:${pasta.id}`, rotulo: pasta.name })),
    ];
  }

  export function pastaDoMenu(acao: string): string | null | undefined {
    if (!acao.startsWith('pasta:')) return undefined;
    const id = acao.slice('pasta:'.length);
    return id === '' ? null : id;
  }

  export function entradasMenuOrdem(
    secoes: readonly { id: string; rotulo: string }[],
    dicio: Dicionario,
  ): EntradaMenu[] {
    return secoes.flatMap((secao): EntradaMenu[] => [
      {
        tipo: 'item',
        id: `subir:${secao.id}`,
        rotulo: traduzir(dicio, 'sidebar.pins.subir', { secao: secao.rotulo }),
      },
      {
        tipo: 'item',
        id: `descer:${secao.id}`,
        rotulo: traduzir(dicio, 'sidebar.pins.descer', { secao: secao.rotulo }),
      },
    ]);
  }

  export function acaoOrdem(acao: string): { id: string; delta: -1 | 1 } | null {
    if (acao.startsWith('subir:')) return { id: acao.slice('subir:'.length), delta: -1 };
    if (acao.startsWith('descer:')) return { id: acao.slice('descer:'.length), delta: 1 };
    return null;
  }

  export function faixaParaAdicionar(carga: CargaArrastada | null): number | null {
    if (carga?.tipo !== 'faixa') return null;
    return idFaixaNumerico(carga.id);
  }
</script>

<script lang="ts">
  import { router } from 'svelte-spa-router';
  import Icone from './Icone.svelte';
  import Simbolo from './Simbolo.svelte';
  import { aplicarOrdemSecoes, barraLateral } from '../lib/barraLateral.svelte';
  import { idiomaAtual } from '../lib/i18n/idioma.svelte';
  import { dicionarioAtivo, formatarNumero, t } from '../lib/i18n/index';
  import { plataforma } from '../lib/janela/plataforma.svelte';
  import { MOLDE_DE_CAPA_LOCAL, urlDaCapa } from '../lib/ipc/capas';
  import { catalogAlbum, catalogArtist, catalogPlaylist, playlistAdd } from '../lib/ipc/commands';
  import { pastasApagar, pastasCriar, pastasListar, pastasMover } from '../lib/ipc/pastas';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import MenuContexto from './comum/MenuContexto.svelte';
  import PastaArvore, { TIPO_CARGA } from './nav/PastaArvore.svelte';
  import { falhaDeCapa } from '../lib/ipc/capaFalha';
  import { ROTA_HISTORICO_COMPLETO, type ItemRecente } from '../lib/ipc/recentes';
  import { iniciaisDe } from '../lib/iniciais';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import { faixasDoDetalhe, mensagemDeFila, mensagemFilaVazia } from '../lib/colecaoTocar';
  import { origemDaColecao } from '../lib/tocador/origem';
  import {
    secoesVisiveis,
    type ContagensColecao,
    type Destino,
    type ItemColecao,
  } from '../lib/navegacao';

  interface Propriedades {
    logada: boolean;
    contagens?: ContagensColecao | null;
    playlists?: ItemPlaylist[];
    recentes?: ItemRecente[];
  }

  let {
    logada,
    contagens = null,
    playlists = [],
    recentes = [],
  }: Propriedades = $props();

  const tocador = getTocador();

  const TAMANHO_CAPA_PLAYLIST = 160;

  const secoes = $derived(
    secoesVisiveis(logada, contagens, dicionarioAtivo()),
  );
  const colecaoOrdenada = $derived(
    aplicarOrdemSecoes(secoes.colecao, barraLateral.pins, barraLateral.ordem),
  );
  const nomesPlaylists = $derived(
    Object.fromEntries(playlists.map((item) => [item.id, item.rotulo])),
  );
  const playlistsVisiveis = $derived(playlists.filter((item) => itemVisivel(item, logada)));
  const convitePlaylists = $derived(precisaEntrar(playlists, logada));
  const dicio = $derived(dicionarioAtivo());
  const localidade = $derived(idiomaAtual.atual);
  const alternarRotulo = $derived(
    barraLateral.recolhida ? t(dicio, 'rail.expandir') : t(dicio, 'rail.recolher'),
  );
  let navegacao: HTMLElement | undefined = $state(undefined);
  let rolagem = $state(false);
  let erroFila = $state<string | null>(null);
  let menuOrdem = $state<{ x: number; y: number } | null>(null);
  let menuPasta = $state<{ playlistId: string; x: number; y: number } | null>(null);
  let pastas = $state<Pasta[]>([]);
  let pastasCarregando = $state(false);
  let pastasErro = $state<string | null>(null);
  let alvoPlaylist = $state<string | null>(null);
  let erroDnd = $state<string | null>(null);

  const entradasOrdem = $derived(
    entradasMenuOrdem(colecaoOrdenada, dicionarioAtivo()),
  );
  const entradasPasta = $derived(entradasMenuPastas(pastas, dicionarioAtivo()));

  $effect(() => {
    barraLateral.definirConta(sessaoAuth.nome);
  });

  $effect(() => {
    if (logada) void carregarPastas();
    else {
      pastas = [];
      pastasErro = null;
    }
  });

  $effect(() => {
    navegacao?.addEventListener('keydown', moverFoco);
    return () => navegacao?.removeEventListener('keydown', moverFoco);
  });

  function medirRolagem(): void {
    const alvo = navegacao;
    rolagem = alvo !== undefined && alvo.scrollHeight > alvo.clientHeight;
  }

  $effect(() => {
    void logada;
    void contagens;
    void playlists.length;
    void recentes.length;
    void barraLateral.recolhida;
    medirRolagem();
    const alvo = navegacao;
    if (alvo === undefined || typeof ResizeObserver === 'undefined') {
      return;
    }
    const observador = new ResizeObserver(medirRolagem);
    observador.observe(alvo);
    return () => observador.disconnect();
  });

  function moverFoco(evento: KeyboardEvent): void {
    if (
      evento.key !== 'ArrowDown' &&
      evento.key !== 'ArrowUp' &&
      evento.key !== 'Home' &&
      evento.key !== 'End'
    ) {
      return;
    }
    const raiz = evento.currentTarget;
    if (!(raiz instanceof HTMLElement)) {
      return;
    }
    const alvos = [...raiz.querySelectorAll('a[href], button')].filter(
      (alvo): alvo is HTMLElement => alvo instanceof HTMLElement && alvo.offsetParent !== null,
    );
    if (alvos.length === 0) {
      return;
    }
    evento.preventDefault();
    if (evento.key === 'Home') {
      alvos[0]?.focus();
      return;
    }
    if (evento.key === 'End') {
      alvos.at(-1)?.focus();
      return;
    }
    const atual = alvos.indexOf(document.activeElement as HTMLElement);
    const passo = evento.key === 'ArrowDown' ? 1 : -1;
    alvos[(atual + passo + alvos.length) % alvos.length]?.focus();
  }

  function rotaAtual(rota: string): 'page' | undefined {
    return router.location === rota ? 'page' : undefined;
  }

  function capaDaPlaylist(item: ItemPlaylist): string | null {
    return urlDaCapa(MOLDE_DE_CAPA_LOCAL, item.imageId ?? null, TAMANHO_CAPA_PLAYLIST);
  }

  function capaDoRecente(item: ItemRecente): string | null {
    return urlDaCapa(MOLDE_DE_CAPA_LOCAL, item.imageId, TAMANHO_CAPA_PLAYLIST);
  }

  async function tocarRecente(item: ItemRecente): Promise<void> {
    erroFila = null;
    try {
      const pagina =
        item.tipo === 'artist'
          ? await catalogArtist(item.itemId)
          : item.tipo === 'playlist'
            ? await catalogPlaylist(item.itemId)
            : await catalogAlbum(item.itemId);
      const ids = faixasDoDetalhe(pagina);
      const origem = origemDaColecao(item.tipo, item.itemId, item.rotulo);
      if (ids.length === 0) {
        erroFila = mensagemFilaVazia(dicio);
        return;
      }
      if (!(await tocador.tocarLista(ids, 0, origem))) erroFila = mensagemDeFila(null, dicio);
    } catch (falha) {
      erroFila = mensagemDeFila(falha, dicio);
    }
  }

  function ancoraDoBotao(evento: MouseEvent): { x: number; y: number } {
    const alvo = evento.currentTarget;
    if (alvo instanceof HTMLElement) {
      const caixa = alvo.getBoundingClientRect();
      return { x: caixa.left, y: caixa.bottom };
    }
    return { x: 0, y: 0 };
  }

  function acionarOrdem(acao: string): void {
    menuOrdem = null;
    const ordem = acaoOrdem(acao);
    if (ordem) barraLateral.moverSecao(ordem.id, ordem.delta);
  }

  function fixado(id: string): boolean {
    return barraLateral.pins.includes(id);
  }

  async function carregarPastas(): Promise<void> {
    if (pastasCarregando) return;
    pastasCarregando = true;
    pastasErro = null;
    try {
      pastas = (await pastasListar()).folders;
    } catch {
      pastasErro = t(dicio, 'pastas.erro');
    } finally {
      pastasCarregando = false;
    }
  }

  async function criarPasta(nome: string): Promise<void> {
    try {
      await pastasCriar(nome);
      await carregarPastas();
    } catch {
      pastasErro = t(dicio, 'pastas.erro');
    }
  }

  async function apagarPasta(id: string): Promise<void> {
    try {
      await pastasApagar(id);
      await carregarPastas();
    } catch {
      pastasErro = t(dicio, 'pastas.erro');
    }
  }

  async function renomearPastaUi(id: string, nome: string): Promise<void> {
    const pasta = pastas.find((candidata) => candidata.id === id);
    if (!pasta) return;
    try {
      await renomearPasta({ criar: pastasCriar, mover: pastasMover, apagar: pastasApagar }, pasta, nome);
      await carregarPastas();
    } catch {
      pastasErro = t(dicio, 'pastas.erro');
    }
  }

  async function moverParaPasta(playlistId: string, folderId: string | null): Promise<void> {
    try {
      await pastasMover(playlistId, folderId);
      await carregarPastas();
    } catch {
      pastasErro = t(dicio, 'pastas.erro');
    }
  }

  function acionarMenuPasta(acao: string): void {
    const aberto = menuPasta;
    menuPasta = null;
    if (!aberto) return;
    const destino = pastaDoMenu(acao);
    if (destino === undefined) return;
    void moverParaPasta(aberto.playlistId, destino);
  }

  function textoDaCarga(evento: DragEvent): string | null {
    const dados = evento.dataTransfer;
    if (!dados) return null;
    return dados.getData(TIPO_CARGA) || null;
  }

  function aoArrastarPlaylist(evento: DragEvent, playlistId: string): void {
    evento.dataTransfer?.setData(TIPO_CARGA, cargaParaTexto({ tipo: 'playlist', id: playlistId }));
    if (evento.dataTransfer) evento.dataTransfer.effectAllowed = 'move';
  }

  function aoSoltarNaPlaylist(evento: DragEvent, playlistId: string): void {
    evento.preventDefault();
    alvoPlaylist = null;
    erroDnd = null;
    const trackId = faixaParaAdicionar(analisarCargaArrastada(textoDaCarga(evento)));
    if (trackId === null) return;
    playlistAdd(playlistId, '', [trackId]).catch(() => {
      erroDnd = t(dicio, 'dnd.soltar-playlist');
    });
  }
</script>

{#snippet destino(item: Destino)}
  <a
    class="item"
    href={'#' + item.rota}
    aria-current={rotaAtual(item.rota)}
    aria-label={item.rotulo}
    title={barraLateral.recolhida ? item.rotulo : undefined}
  >
    <Icone nome={item.icone} />
    <span class="rotulo">{item.rotulo}</span>
    {#if contagemVisivel(item.contagem)}
      <span class="contagem">{formatarNumero(item.contagem, localidade)}</span>
    {/if}
  </a>
{/snippet}

{#snippet itemColecao(item: ItemColecao)}
  <a
    class="item"
    href={'#' + item.rota}
    aria-current={rotaAtual(item.rota)}
    aria-label={item.rotulo}
    title={barraLateral.recolhida ? item.rotulo : undefined}
  >
    <Icone nome={item.icone} />
    <span class="rotulo">{item.rotulo}</span>
    {#if contagemVisivel(item.contagem)}
      <span class="contagem">{formatarNumero(item.contagem, localidade)}</span>
    {/if}
  </a>
{/snippet}

{#snippet linhaPlaylist(item: ItemPlaylist, capa: string | null)}
  <a
    class="playlist"
    href={'#' + item.rota}
    aria-label={item.rotulo}
    title={barraLateral.recolhida ? item.rotulo : undefined}
    draggable="true"
    data-alvo={alvoPlaylist === item.id ? '' : undefined}
    ondragstart={(evento) => aoArrastarPlaylist(evento, item.id)}
    ondragover={(evento) => {
      evento.preventDefault();
      alvoPlaylist = item.id;
    }}
    ondragleave={() => {
      if (alvoPlaylist === item.id) alvoPlaylist = null;
    }}
    ondrop={(evento) => aoSoltarNaPlaylist(evento, item.id)}
  >
    <span class="playlist-arte" aria-hidden="true">
      <Icone nome="lista-musica" tamanho="pequeno" />
      {#if capa}
        <img class="playlist-capa" src={capa} alt="" loading="lazy" {@attach falhaDeCapa(capa)} />
      {/if}
    </span>
    <span class="playlist-texto">
      <span class="playlist-titulo">{item.rotulo}</span>
    </span>
  </a>
{/snippet}

{#snippet linhaRecente(item: ItemRecente, capa: string | null)}
  <div class="recente-linha">
    <a
      class="playlist"
      href={'#' + item.rota}
      aria-label={item.subtipo ? `${item.rotulo}, ${item.subtipo}` : item.rotulo}
      title={barraLateral.recolhida ? item.rotulo : undefined}
    >
      <span class="playlist-arte" aria-hidden="true">
        {#if item.tipo === 'artist'}
          <span class="playlist-iniciais">{iniciaisDe(item.rotulo)}</span>
        {:else}
          <Icone nome={item.tipo === 'playlist' ? 'lista-musica' : 'album'} tamanho="pequeno" />
        {/if}
        {#if capa}
          <img class="playlist-capa" src={capa} alt="" loading="lazy" {@attach falhaDeCapa(capa)} />
        {/if}
      </span>
      <span class="playlist-texto">
        <span class="playlist-titulo">{item.rotulo}</span>
        {#if item.subtipo}
          <span class="playlist-subtipo">{item.subtipo}</span>
        {/if}
      </span>
    </a>
    <button
      type="button"
      class="tocar"
      aria-label={t(dicio, 'comum.reproduzir-titulo', { titulo: item.rotulo })}
      onclick={() => void tocarRecente(item)}
    >
      <Icone nome="tocar" />
    </button>
  </div>
{/snippet}

{#snippet convite(rotulo: string)}
  <li>
    <a class="item" href="#/auth" aria-label={rotulo} title={barraLateral.recolhida ? rotulo : undefined}>
      <Icone nome="entrar" />
      <span class="rotulo">{t(dicio, 'rail.entrar')}</span>
    </a>
  </li>
{/snippet}

<aside class="trilho" data-recolhida={barraLateral.recolhida} data-so={plataforma.sistema}>
  <div class="cabecalho">
    {#if plataforma.sistema !== 'macos'}
      <a
        class="marca"
        href="#/"
        aria-label={t(dicio, 'janela.inicio')}
        title={barraLateral.recolhida ? t(dicio, 'janela.musica') : undefined}
        aria-current={rotaAtual('/')}
      >
        <Simbolo />
      </a>
    {/if}
    <button
      type="button"
      class="recolher"
      aria-expanded={!barraLateral.recolhida}
      aria-label={alternarRotulo}
      title={alternarRotulo}
      onclick={() => barraLateral.alternar()}
    >
      <Icone nome={barraLateral.recolhida ? 'expandir' : 'recolher'} tamanho="pequeno" />
    </button>
  </div>

  <nav class="navegacao" aria-label={t(dicio, 'rail.principal')} bind:this={navegacao} data-rolagem={rolagem}>
    <ul class="grupo">
      {#each secoes.principal as item (item.rota)}
        <li>{@render destino(item)}</li>
      {/each}
    </ul>

    {#if secoes.colecao.length > 0}
      <div class="secao">
        <div class="titulo-linha">
          <a
            class="titulo-grupo titulo-hub"
            href="#/library"
            aria-label={t(dicio, 'rail.ver-colecoes')}
            aria-current={rotaAtual('/library')}
            title={barraLateral.recolhida ? t(dicio, 'rail.ver-colecoes') : undefined}
          >
            {t(dicio, 'rail.colecao')}
          </a>
          <button
            type="button"
            class="ordem-secoes"
            aria-label={t(dicio, 'sidebar.pins.ordem')}
            aria-haspopup="menu"
            onclick={(evento) => {
              menuOrdem = ancoraDoBotao(evento);
            }}
          >
            <Icone nome="reticencias" tamanho="pequeno" />
          </button>
        </div>
        <ul class="grupo" aria-label={t(dicio, 'rail.colecao')}>
          {#each colecaoOrdenada as item (item.id)}
            <li>
              <div class="colecao-linha">
                {@render itemColecao(item)}
                <button
                  type="button"
                  class="fixar"
                  aria-pressed={fixado(item.id)}
                  aria-label={t(
                    dicio,
                    fixado(item.id) ? 'sidebar.pins.desafixar' : 'sidebar.pins.fixar',
                    { secao: item.rotulo },
                  )}
                  onclick={() => barraLateral.alternarPin(item.id)}
                >
                  <Icone nome="favorito" tamanho="pequeno" preenchido={fixado(item.id)} />
                </button>
              </div>
            </li>
          {/each}
        </ul>
      </div>
    {/if}

    {#if logada}
      <div class="secao">
        <PastaArvore
          pastas={pastas}
          nomesPlaylists={nomesPlaylists}
          carregando={pastasCarregando}
          erro={pastasErro}
          aoCriar={(nome) => void criarPasta(nome)}
          aoApagar={(id) => void apagarPasta(id)}
          aoRenomear={(id, nome) => void renomearPastaUi(id, nome)}
          aoMoverPlaylist={(playlistId, pastaId) => void moverParaPasta(playlistId, pastaId)}
          aoRecarregar={() => void carregarPastas()}
        />
      </div>
    {/if}

    {#if logada && recentes.length > 0}
      <div class="secao">
        <p class="titulo-grupo">{t(dicio, 'rail.tocados-recentes')}</p>
        {#if erroFila}<p class="erro" role="alert">{erroFila}</p>{/if}
        <ul class="grupo" aria-label={t(dicio, 'rail.tocados-recentes')}>
          {#each recentes as item (item.id)}
            <li>{@render linhaRecente(item, capaDoRecente(item))}</li>
          {/each}
          <li>
            <a
              class="item"
              href={'#' + ROTA_HISTORICO_COMPLETO}
              aria-current={rotaAtual(ROTA_HISTORICO_COMPLETO)}
              aria-label={t(dicio, 'rail.historico-completo')}
              title={barraLateral.recolhida ? t(dicio, 'rail.historico-completo') : undefined}
            >
              <Icone nome="recentes" />
              <span class="rotulo">{t(dicio, 'rail.historico-completo')}</span>
            </a>
          </li>
        </ul>
      </div>
    {/if}

    {#if playlists.length > 0}
      <div class="secao">
        <p class="titulo-grupo">{t(dicio, 'rail.playlists')}</p>
        {#if erroDnd}<p class="erro" role="alert">{erroDnd}</p>{/if}
        <ul class="grupo" aria-label={t(dicio, 'rail.playlists')}>
          {#if convitePlaylists}
            {@render convite(t(dicio, 'rail.entrar-playlists'))}
          {/if}
          {#each playlistsVisiveis as item (item.id)}
            {@const capa = capaDaPlaylist(item)}
            <li>
              <div class="playlist-linha">
                {@render linhaPlaylist(item, capa)}
                <button
                  type="button"
                  class="mover-pasta"
                  aria-label={t(dicio, 'pastas.mover-para')}
                  aria-haspopup="menu"
                  onclick={(evento) => {
                    menuPasta = { playlistId: item.id, ...ancoraDoBotao(evento) };
                  }}
                >
                  <Icone nome="reticencias" tamanho="pequeno" />
                </button>
              </div>
              {#if alvoPlaylist === item.id}
                <p class="dica-alvo" role="status">{t(dicio, 'dnd.soltar-playlist')}</p>
              {/if}
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  </nav>

  {#if menuOrdem}
    <MenuContexto
      rotulo={t(dicio, 'sidebar.pins.ordem')}
      titulo={t(dicio, 'sidebar.pins.ordem')}
      itens={entradasOrdem}
      x={menuOrdem.x}
      y={menuOrdem.y}
      aoAcionar={acionarOrdem}
      aoFechar={() => {
        menuOrdem = null;
      }}
    />
  {/if}

  {#if menuPasta}
    <MenuContexto
      rotulo={t(dicio, 'pastas.mover-para')}
      titulo={t(dicio, 'pastas.mover-para')}
      itens={entradasPasta}
      x={menuPasta.x}
      y={menuPasta.y}
      aoAcionar={acionarMenuPasta}
      aoFechar={() => {
        menuPasta = null;
      }}
    />
  {/if}

  <ul class="grupo rodape">
    {#each secoes.rodape as item (item.rota)}
      <li>{@render destino(item)}</li>
    {/each}
  </ul>
</aside>

<style>
  .trilho {
    z-index: var(--tl-z-content);
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-lg);
    inline-size: var(--tl-size-rail);
    block-size: 100%;
    padding-block: var(--tl-space-lg) var(--tl-space-md);
    padding-inline: var(--tl-space-md);
    border-inline-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    padding-block-end: var(--tl-space-md);
  }

  .trilho:not([data-so='macos']) .cabecalho {
    justify-content: space-between;
  }

  .trilho[data-so='macos'] {
    padding-inline: var(--tl-space-lg);
  }

  .trilho[data-so='macos'] .cabecalho {
    min-block-size: calc(var(--toggle-mac) + var(--tl-space-sm));
    padding-block-end: var(--tl-space-sm);
  }

  .trilho[data-so='macos'] .recolher {
    position: fixed;
    inset-block-start: var(--tl-space-lg);
    inset-inline-start: var(--toggle-esquerda);
    z-index: var(--tl-z-overlay);
    inline-size: var(--toggle-mac);
    block-size: var(--toggle-mac);
  }

  .trilho[data-so='macos'] .item {
    padding-inline: calc(
      (var(--tl-size-sidebar-row) - var(--tl-space-lg) - var(--tl-space-xs)) / 2
    );
  }

  .marca {
    display: block flex;
    align-items: center;
    justify-content: center;
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-text-primary);
    transition:
      color var(--tl-motion-fast) var(--tl-motion-easing-standard),
      filter var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover,
    &:focus-visible {
      color: var(--tl-color-focus);
      filter:
        drop-shadow(0 0 var(--tl-space-sm) color-mix(in oklab, var(--tl-color-focus) 36%, transparent))
        drop-shadow(0 0 var(--tl-space-xl) color-mix(in oklab, var(--tl-color-focus) 14%, transparent));
    }
  }

  .recolher {
    display: block flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);
    transition: color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover {
      color: var(--tl-color-text-primary);
    }
  }

  .navegacao {
    display: block flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: var(--tl-space-lg);
    min-block-size: 0;
    overflow-block: auto;
    overscroll-behavior-block: contain;
  }

  .navegacao[data-rolagem='true'] {
    scrollbar-gutter: stable;
  }

  @supports not (scrollbar-gutter: stable) {
    .navegacao[data-rolagem='true'] {
      padding-inline-end: var(--tl-space-sm);
    }
  }

  .grupo {
    display: block grid;
    gap: var(--tl-space-xxs);
  }

  .secao {
    display: block grid;
    gap: var(--tl-space-xxs);
  }

  .titulo-grupo {
    display: block flow;
    padding-block: var(--tl-space-sm) var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .titulo-hub {
    flex: 1 1 auto;
    min-inline-size: 0;
    text-decoration: none;

    &:hover,
    &:focus-visible {
      color: var(--tl-color-text-primary);
    }
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .item {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    position: relative;
    min-block-size: var(--tl-size-sidebar-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    cursor: pointer;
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

    &[aria-current='page'] {
      background-color: var(--tl-color-overlay-selected);
      color: var(--tl-color-text-primary);

      &::before {
        content: '';
        position: absolute;
        inset-inline-start: 0;
        inset-block: var(--tl-space-sm);
        inline-size: calc(var(--tl-size-hairline) * 2);
        border-radius: var(--tl-radius-pill);
        background-color: var(--tl-accent-efetivo);
      }
    }
  }

  .rotulo {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .contagem {
    margin-inline-start: auto;
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-size-micro);
    font-variant-numeric: tabular-nums;
  }

  .item[aria-current='page'] .contagem {
    color: var(--tl-accent-efetivo);
  }

  .playlist {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-md);
    min-block-size: var(--tl-size-track-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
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

  .playlist-arte {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    border-radius: var(--tl-radius-art);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-secondary);
    overflow: hidden;
  }

  .playlist-arte > * {
    grid-area: 1 / 1;
  }

  .playlist-iniciais {
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .playlist-capa {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .playlist-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .playlist-titulo {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
  }

  .playlist-subtipo {
    overflow: hidden;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .recente-linha {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    column-gap: var(--tl-space-xs);
  }

  .tocar {
    position: relative;
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    opacity: 0;
    pointer-events: none;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      opacity: 1;
      pointer-events: auto;
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .recente-linha:hover .tocar,
  .recente-linha:focus-within .tocar {
    opacity: 1;
    pointer-events: auto;
  }

  .rodape {
    margin-block-start: auto;
    padding-block-start: var(--tl-space-sm);
  }

  .titulo-linha {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
  }

  .ordem-secoes,
  .fixar,
  .mover-pasta {
    display: block flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    flex: none;
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);

    &:hover {
      color: var(--tl-color-text-primary);
    }
  }

  .fixar[aria-pressed='true'] {
    color: var(--tl-color-focus);
  }

  .colecao-linha {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .colecao-linha .item {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .playlist-linha {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .playlist-linha .playlist {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .playlist[data-alvo] {
    outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
    outline-offset: calc(var(--tl-size-focus-ring) * -1);
    background-color: var(--tl-color-surface-raised);
  }

  .dica-alvo {
    margin: 0;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-focus);
    font-size: var(--tl-type-size-micro);
  }

  .trilho[data-recolhida='true'] {
    inline-size: var(--tl-size-rail-collapsed);
    border-inline-end: none;

    .rotulo,
    .titulo-grupo,
    .contagem,
    .playlist-texto,
    .tocar,
    .fixar,
    .ordem-secoes,
    .mover-pasta,
    .dica-alvo {
      display: none;
    }

    .item {
      justify-content: center;
    }

    .playlist {
      grid-template-columns: minmax(0, 1fr);
      justify-items: center;
      padding-inline: 0;
    }
  }

  .trilho:not([data-so='macos'])[data-recolhida='true'] {
    .cabecalho {
      display: block grid;
      place-items: center;
      align-self: center;
    }

    .marca,
    .recolher {
      grid-area: 1 / 1;
    }

    .marca {
      padding-inline: var(--tl-space-sm);
    }

    .recolher {
      opacity: 0;
    }

    .cabecalho:is(:hover, :focus-within) {
      .marca {
        opacity: 0;
      }

      .recolher {
        opacity: 1;
      }
    }
  }

  .trilho[data-so='macos'][data-recolhida='true'] {
    .item {
      inline-size: var(--tl-size-sidebar-row);
    }
  }

  @media (hover: none) {
    .tocar {
      opacity: 1;
      pointer-events: auto;
    }
  }

  @media (pointer: coarse) {
    .recente-linha {
      column-gap: var(--tl-space-md);
    }

    .tocar::before {
      content: '';
      position: absolute;
      inset: calc(var(--tl-space-sm) * -1);
      border-radius: var(--tl-radius-pill);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .trilho {
      transition: inline-size var(--tl-motion-base) var(--tl-motion-easing-standard);
    }

    .tocar {
      transition:
        opacity var(--tl-motion-fast) var(--tl-motion-easing-standard),
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }

    .trilho:not([data-so='macos'])[data-recolhida='true'] {
      .marca,
      .recolher {
        transition:
          opacity var(--tl-motion-fast) var(--tl-motion-easing-standard),
          scale var(--tl-motion-fast) var(--tl-motion-easing-standard);
      }

      .recolher {
        scale: 0.6;
      }

      .cabecalho:is(:hover, :focus-within) {
        .marca {
          scale: 0.6;
        }

        .recolher {
          scale: 1;
        }
      }
    }
  }

</style>
