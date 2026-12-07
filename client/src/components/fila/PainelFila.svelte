<script module lang="ts">
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  import type { ItemFila } from '../../lib/fila/filaPainel.svelte';
  import type { EntradaMenu, ItemMenu } from '../comum/MenuContexto.svelte';

  export const ID_BLOQUEAR_ARTISTA = 'bloquear-artista';
  export const ID_DESBLOQUEAR_ARTISTA = 'desbloquear-artista';

  export function comAcoesRicas(
    base: EntradaMenu[],
    item: ItemFila,
    bloqueado: boolean,
    dicio?: Dicionario,
  ): EntradaMenu[] {
    if (item.artistaId === null) return base;
    const texto = (chave: string, padrao: string): string =>
      dicio ? traduzir(dicio, chave) : padrao;
    const rica: ItemMenu = bloqueado
      ? {
          tipo: 'item',
          id: ID_DESBLOQUEAR_ARTISTA,
          rotulo: texto('fila.rica.desbloquear', 'Voltar a tocar este artista'),
        }
      : {
          tipo: 'item',
          id: ID_BLOQUEAR_ARTISTA,
          rotulo: texto('fila.rica.bloquear', 'Não tocar este artista'),
        };
    if (base.length === 0) return [rica];
    return [...base, { tipo: 'separador', id: 'separador-fila-rica' }, rica];
  }
</script>

<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import Icone from '../Icone.svelte';
  import Botao from '../comum/Botao.svelte';
  import Dialogo from '../comum/Dialogo.svelte';
  import MenuContexto from '../comum/MenuContexto.svelte';
  import Vazio from '../comum/Vazio.svelte';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import {
    queueBlockArtist,
    queueRestore,
    queueSkipOccurrence,
    queueUnblockArtist,
  } from '../../lib/ipc/commands';
  import { deveAlternarFila } from '../../lib/fila/atalhoFila';
  import {
    descricaoLimpeza,
    rotuloContagem,
    rotuloOrigem,
    tituloDoItem,
    type EntradaFila,
    type FilaPainel,
  } from '../../lib/fila/filaPainel.svelte';
  import { filaPainel } from '../../lib/fila/filaPainelInstancia';
  import { focoDentroDoPainel } from '../../lib/fila/focoPainel';
  import { rolarAreaParaOTopo } from '../../lib/fila/posicionarFila';
  import { destinoFinalDaSoltura, fendaDaSoltura } from '../../lib/fila/reordenarFila';
  import { pedirNavegacao } from '../../lib/janela/navegacao';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { entradasDoMenu, rotaDoAlbum, rotaDoArtista } from './menuFaixa';

  interface Propriedades {
    fila?: FilaPainel;
  }

  type SecaoFila = 'historico' | 'atual' | 'proxima';

  interface ArrastoEmCurso {
    de: number;
    antesDe: number;
    indiceAtual: number;
  }

  interface CandidatoAArrasto {
    de: number;
    ponteiro: number;
    x: number;
    y: number;
    cancelado: boolean;
  }

  interface MenuAberto {
    entrada: EntradaFila;
    secao: SecaoFila;
    indiceAtual: number;
    x: number;
    y: number;
  }

  let { fila = filaPainel }: Propriedades = $props();

  const TAMANHO_CAPA = 80;
  const LIMIAR_ARRASTO = 4;
  const MARGEM_ROLAGEM = 32;
  const PASSO_ROLAGEM = 16;

  const idBase = $props.id();
  const idAjuda = `${idBase}-ajuda`;
  const idHistorico = `${idBase}-historico`;
  const idAtual = `${idBase}-atual`;
  const idProximas = `${idBase}-proximas`;

  let painel = $state<HTMLElement | null>(null);
  let arrasto = $state<ArrastoEmCurso | null>(null);
  let menu = $state<MenuAberto | null>(null);
  let candidato: CandidatoAArrasto | null = null;
  let cliqueSuprimido = false;
  let erroRica = $state<string | null>(null);
  const bloqueados = new SvelteSet<string>();

  const itens = $derived(fila.itens);
  const atual = $derived(itens[fila.indice] ?? null);
  const dicio = $derived(dicionarioAtivo());
  const contagem = $derived(rotuloContagem(itens.length));
  const origem = $derived(rotuloOrigem(fila.origem, dicio));
  const anuncio = $derived(
    fila.carregando && itens.length === 0
      ? t(dicio, 'fila.anuncio-carregando')
      : atual === null
        ? t(dicio, 'fila.anuncio-vazia')
        : t(dicio, 'fila.anuncio-tocando', { titulo: tituloDoItem(atual) }),
  );

  onMount(() => {
    void fila.iniciar();
  });

  $effect(() => {
    if (!fila.aguardandoPosicionamento || fila.carregando || fila.historicoCarregando) return;
    void tick().then(() => {
      const area = painel?.querySelector<HTMLElement>('[data-fila-rolagem]');
      const alvo = painel?.querySelector<HTMLElement>('[data-fila-atual]');
      if (area && alvo) rolarAreaParaOTopo(area, alvo);
      fila.confirmarPosicionamento();
    });
  });

  function rotuloTocar(item: ItemFila): string {
    const artista = item.artista ?? '';
    const titulo = tituloDoItem(item);
    return artista === ''
      ? t(dicio, 'fila.tocar-simples', { titulo })
      : t(dicio, 'fila.tocar-com-artista', { titulo, artista });
  }

  function ancorar(no: HTMLElement) {
    painel = no;
    return () => {
      painel = null;
    };
  }

  function focarLinha(indice: number): void {
    painel?.querySelector<HTMLElement>(`[data-fila-indice="${indice}"]`)?.focus();
  }

  async function moverEFocar(de: number, para: number): Promise<void> {
    if (!(await fila.mover(de, para))) return;
    await tick();
    focarLinha(para);
  }

  async function removerEFocar(indice: number): Promise<void> {
    if (!(await fila.remover(indice))) return;
    await tick();
    focarLinha(Math.min(indice, fila.itens.length - 1));
  }

  function aoTocar(entrada: EntradaFila, secao: SecaoFila): void {
    if (cliqueSuprimido) return;
    if (secao === 'historico' && entrada.playId !== undefined) {
      void fila.tocarHistorico(entrada.playId);
      return;
    }
    void fila.tocar(entrada.indice);
  }

  async function aoRolar(evento: Event): Promise<void> {
    const area = evento.currentTarget;
    if (!(area instanceof HTMLElement)) return;
    if (area.scrollTop > 0 || !fila.historicoTemMais || fila.historicoCarregandoMais) return;
    const alturaAnterior = area.scrollHeight;
    if (!(await fila.carregarMaisHistorico())) return;
    await tick();
    area.scrollTop += area.scrollHeight - alturaAnterior;
  }

  function suprimirProximoClique(): void {
    cliqueSuprimido = true;
    setTimeout(() => {
      cliqueSuprimido = false;
    }, 0);
  }

  function centrosDasProximas(): number[] {
    const linhas = painel?.querySelectorAll<HTMLElement>('[data-fila-proxima]') ?? [];
    return Array.from(linhas, (linha) => {
      const caixa = linha.getBoundingClientRect();
      return caixa.top + caixa.height / 2;
    });
  }

  function rolarNaBorda(y: number): void {
    const area = painel?.querySelector<HTMLElement>('[data-fila-rolagem]');
    if (!area) return;
    const caixa = area.getBoundingClientRect();
    if (y < caixa.top + MARGEM_ROLAGEM) area.scrollTop -= PASSO_ROLAGEM;
    else if (y > caixa.bottom - MARGEM_ROLAGEM) area.scrollTop += PASSO_ROLAGEM;
  }

  function aoPressionar(evento: PointerEvent, de: number): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLElement)) return;
    if (evento.button !== 0 || evento.pointerType === 'touch' || fila.ocupada) return;
    candidato = {
      de,
      ponteiro: evento.pointerId,
      x: evento.clientX,
      y: evento.clientY,
      cancelado: false,
    };
    alvo.setPointerCapture(evento.pointerId);
  }

  function aoMover(evento: PointerEvent): void {
    if (candidato === null || candidato.cancelado || evento.pointerId !== candidato.ponteiro) {
      return;
    }
    const distancia = Math.hypot(evento.clientX - candidato.x, evento.clientY - candidato.y);
    if (arrasto === null && distancia < LIMIAR_ARRASTO) return;
    arrasto = {
      de: candidato.de,
      antesDe: fila.indice + 1 + fendaDaSoltura(evento.clientY, centrosDasProximas()),
      indiceAtual: arrasto?.indiceAtual ?? fila.indice,
    };
    rolarNaBorda(evento.clientY);
  }

  function aoSoltar(evento: PointerEvent): void {
    if (candidato === null || evento.pointerId !== candidato.ponteiro) return;
    const concluido = arrasto;
    const cancelado = candidato.cancelado;
    encerrarArrasto();
    if (concluido !== null || cancelado) suprimirProximoClique();
    if (concluido === null || fila.indice !== concluido.indiceAtual) return;
    void moverEFocar(concluido.de, destinoFinalDaSoltura(concluido.de, concluido.antesDe));
  }

  function encerrarArrasto(): void {
    candidato = null;
    arrasto = null;
  }

  function cancelarArrasto(): void {
    arrasto = null;
    if (candidato !== null) candidato = { ...candidato, cancelado: true };
  }

  function posicaoDaSoltura(entrada: EntradaFila): 'antes' | 'depois' | undefined {
    if (arrasto === null) return undefined;
    if (destinoFinalDaSoltura(arrasto.de, arrasto.antesDe) === arrasto.de) return undefined;
    if (arrasto.antesDe === entrada.indice) return 'antes';
    const ultima = itens.length - 1;
    if (arrasto.antesDe > ultima && entrada.indice === ultima) return 'depois';
    return undefined;
  }

  function aoTeclarLinha(evento: KeyboardEvent, entrada: EntradaFila): void {
    if (!evento.altKey || evento.ctrlKey || evento.metaKey || evento.shiftKey) return;
    const passo = evento.key === 'ArrowUp' ? -1 : evento.key === 'ArrowDown' ? 1 : 0;
    if (passo === 0) return;
    evento.preventDefault();
    void moverEFocar(entrada.indice, entrada.indice + passo);
  }

  function abrirMenu(evento: MouseEvent, entrada: EntradaFila, secao: SecaoFila): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLElement)) return;
    const caixa = alvo.getBoundingClientRect();
    menu = { entrada, secao, indiceAtual: fila.indice, x: caixa.left, y: caixa.bottom };
  }

  function entradaContinuaValida(aberto: MenuAberto): boolean {
    if (aberto.secao === 'historico') {
      return fila.historico.some((entrada) => entrada.chave === aberto.entrada.chave);
    }
    return (
      fila.indice === aberto.indiceAtual &&
      fila.itens[aberto.entrada.indice]?.id === aberto.entrada.item.id
    );
  }

  function acionar(id: string, aberto: MenuAberto): void {
    if (!entradaContinuaValida(aberto)) return;
    const { entrada } = aberto;
    if (id === 'tocar') aoTocar(entrada, aberto.secao);
    else if (id === 'mover-cima') void moverEFocar(entrada.indice, entrada.indice - 1);
    else if (id === 'mover-baixo') void moverEFocar(entrada.indice, entrada.indice + 1);
    else if (id === 'remover') void removerEFocar(entrada.indice);
    else if (id === 'abrir-album') irPara(rotaDoAlbum(entrada.item));
    else if (id === 'abrir-artista') irPara(rotaDoArtista(entrada.item));
    else if (id === ID_BLOQUEAR_ARTISTA) void alternarBloqueio(entrada.item, true);
    else if (id === ID_DESBLOQUEAR_ARTISTA) void alternarBloqueio(entrada.item, false);
  }

  async function pularOcorrencia(): Promise<void> {
    erroRica = null;
    try {
      await queueSkipOccurrence();
      await fila.carregar();
    } catch {
      erroRica = t(dicio, 'fila.rica.erro');
    }
  }

  async function restaurarFila(): Promise<void> {
    erroRica = null;
    try {
      await queueRestore();
      await fila.carregar();
    } catch {
      erroRica = t(dicio, 'fila.rica.erro');
    }
  }

  async function alternarBloqueio(item: ItemFila, bloquear: boolean): Promise<void> {
    if (item.artistaId === null) return;
    erroRica = null;
    try {
      if (bloquear) {
        await queueBlockArtist(item.artistaId, item.artista);
        bloqueados.add(item.artistaId);
      } else {
        await queueUnblockArtist(item.artistaId, item.artista);
        bloqueados.delete(item.artistaId);
      }
      await fila.carregar();
    } catch {
      erroRica = t(dicio, 'fila.rica.erro');
    }
  }

  function irPara(rota: string | null): void {
    if (rota !== null) pedirNavegacao(rota);
  }

  function aoTeclar(evento: KeyboardEvent): void {
    if (fila.confirmandoLimpeza) return;
    if (arrasto !== null && evento.key === 'Escape') {
      evento.preventDefault();
      cancelarArrasto();
      return;
    }
    if (!fila.aberta) {
      if (deveAlternarFila(evento)) {
        evento.preventDefault();
        void fila.abrir();
      }
      return;
    }
    if (evento.defaultPrevented) return;
    if (deveAlternarFila(evento)) {
      evento.preventDefault();
      fila.fechar();
      return;
    }
    if (evento.key === 'Escape' && focoDentroDoPainel(painel, document.activeElement)) {
      evento.preventDefault();
      fila.fechar();
    }
  }
</script>

<svelte:window onkeydown={aoTeclar} />

{#snippet linha(entrada: EntradaFila, secao: SecaoFila)}
  {@const item = entrada.item}
  {@const capa = urlDaCapa(item.images, item.imagemId, TAMANHO_CAPA)}
  {@const acoes = comAcoesRicas(
    entradasDoMenu(entrada, { indiceAtual: fila.indice, total: itens.length }, secao === 'historico' ? 'historico' : undefined, dicio),
    item,
    item.artistaId !== null && bloqueados.has(item.artistaId),
    dicio,
  )}
  {@const reordenavel = secao === 'proxima'}
  <li
    class="item"
    aria-current={secao === 'atual' ? 'true' : undefined}
    data-fila-proxima={reordenavel ? '' : undefined}
    data-arrastada={arrasto?.de === entrada.indice ? '' : undefined}
    data-soltura={posicaoDaSoltura(entrada)}
  >
    <button
      type="button"
      class="tocar"
      aria-label={rotuloTocar(item)}
      aria-disabled={fila.ocupada ? 'true' : undefined}
      aria-keyshortcuts={reordenavel ? 'Alt+ArrowUp Alt+ArrowDown' : undefined}
      aria-describedby={reordenavel ? idAjuda : undefined}
      data-fila-indice={entrada.indice}
      onclick={() => aoTocar(entrada, secao)}
      onkeydown={reordenavel ? (evento) => aoTeclarLinha(evento, entrada) : undefined}
      onpointerdown={reordenavel ? (evento) => aoPressionar(evento, entrada.indice) : undefined}
      onpointermove={reordenavel ? aoMover : undefined}
      onpointerup={reordenavel ? aoSoltar : undefined}
      onpointercancel={reordenavel ? encerrarArrasto : undefined}
    >
      <span class="capa" aria-hidden="true">
        {#if capa}
          <img
            class="capa-imagem"
            src={capa}
            alt=""
            loading="lazy"
            draggable="false"
            {@attach falhaDeCapa(capa)}
          />
        {:else}
          <Icone nome="musica" tamanho="pequeno" />
        {/if}
      </span>
      <span class="texto">
        <span class="faixa-titulo">{tituloDoItem(item)}</span>
        {#if item.artista !== null}
          <span class="faixa-artista">{item.artista}</span>
        {/if}
      </span>
    </button>
    {#if acoes.length > 0}
      <button
        type="button"
        class="acoes"
        aria-label={t(dicio, 'fila.acoes-para', { titulo: tituloDoItem(item) })}
        aria-haspopup="menu"
        aria-expanded={menu?.entrada.chave === entrada.chave}
        onclick={(evento) => abrirMenu(evento, entrada, secao)}
      >
        <Icone nome="reticencias-arredondadas" tamanho="pequeno" />
      </button>
    {/if}
    {#if item.albumId !== null}
      <a
        class="album"
        href={`#/detail/${encodeURIComponent(item.albumId)}?tipo=album&faixa=${encodeURIComponent(item.id)}`}
        aria-label={t(dicio, 'fila.abrir-album-de', { titulo: tituloDoItem(item) })}
        title={t(dicio, 'fila.abrir-album')}
      >
        <Icone nome="chevron" tamanho="pequeno" />
      </a>
    {/if}
  </li>
{/snippet}

{#if fila.aberta}
  <div class="coluna">
    <aside
      class="fila"
      aria-label={t(dicio, 'fila.painel-rotulo')}
      data-fila-painel
      data-arrastando={arrasto === null ? undefined : ''}
      {@attach ancorar}
    >
      <header class="cabecalho">
        <h2 class="titulo">{t(dicio, 'fila.painel')}</h2>
        <span class="contagem">{contagem}</span>
        <button
          type="button"
          class="fechar"
          data-focus-key="fila-fechar"
          aria-label={t(dicio, 'fila.fechar')}
          onclick={() => fila.fechar()}
        >
          <Icone nome="fechar" tamanho="pequeno" />
        </button>
      </header>

      {#if origem !== null}
        <div class="origem">
          <p class="origem-rotulo">{t(dicio, 'fila.tocando-de')}</p>
          <p class="origem-nome">{origem}</p>
        </div>
      {/if}

      <p class="tl-visualmente-oculto" aria-live="polite" aria-atomic="true">{anuncio}</p>
      <p class="tl-visualmente-oculto" aria-live="polite" aria-atomic="true">{fila.aviso}</p>
      {#if fila.proximas.length > 0}
        <p class="tl-visualmente-oculto" id={idAjuda}>
          {t(dicio, 'fila.ajuda-reordenar')}
        </p>
      {/if}

      <div class="conteudo" data-fila-rolagem onscroll={aoRolar}>
        {#if fila.erro !== null}
          <p class="erro" role="alert">{fila.erro}</p>
        {/if}

        {#if fila.erroHistorico !== null}
          <p class="erro" role="alert">{fila.erroHistorico}</p>
        {/if}

        {#if (fila.carregando || fila.historicoCarregando) && itens.length === 0 && fila.historico.length === 0}
          <p class="nota" role="status">{t(dicio, 'fila.carregando')}</p>
        {:else if itens.length === 0 && fila.historico.length === 0}
          <Vazio
            titulo={t(dicio, 'fila.vazia-titulo')}
            corpo={t(dicio, 'fila.vazia-corpo')}
            glifo="fila"
          />
        {:else}
          {#if fila.historico.length > 0}
            <section class="secao" aria-labelledby={idHistorico}>
              <h3 class="secao-titulo" id={idHistorico}>{t(dicio, 'fila.historico')}</h3>
              <ol class="lista">
                {#each fila.historico as entrada (entrada.chave)}
                  {@render linha(entrada, 'historico')}
                {/each}
              </ol>
            </section>
          {/if}
          <div class="trecho-ativo">
            {#if fila.atual !== null}
              <section class="secao" aria-labelledby={idAtual} data-fila-atual>
                <h3 class="secao-titulo" id={idAtual}>{t(dicio, 'fila.tocando-agora')}</h3>
                <ol class="lista">
                  {@render linha(fila.atual, 'atual')}
                </ol>
              </section>
            {/if}
            {#if fila.proximas.length > 0}
              <section class="secao" aria-labelledby={idProximas}>
                <h3 class="secao-titulo" id={idProximas}>{t(dicio, 'fila.a-seguir')}</h3>
                <ol class="lista">
                  {#each fila.proximas as entrada (entrada.chave)}
                    {@render linha(entrada, 'proxima')}
                  {/each}
                </ol>
              </section>
            {/if}
          </div>
        {/if}
      </div>

      <footer class="rodape">
        {#if erroRica !== null}
          <p class="erro" role="alert">{erroRica}</p>
        {/if}
        {#if itens.length > 0}
          <Botao
            variante="secundario"
            desabilitado={fila.ocupada}
            aoClicar={() => fila.pedirLimpeza()}
          >
            {t(dicio, 'fila.limpar')}
          </Botao>
          <div class="acoes-rapidas">
            <Botao
              variante="secundario"
              desabilitado={fila.ocupada}
              aoClicar={() => void pularOcorrencia()}
            >
              {t(dicio, 'fila.rica.pular')}
            </Botao>
            <Botao
              variante="secundario"
              desabilitado={fila.ocupada}
              aoClicar={() => void restaurarFila()}
            >
              {t(dicio, 'fila.rica.restaurar')}
            </Botao>
          </div>
        {/if}
      </footer>
    </aside>
  </div>
{/if}

{#if menu !== null}
  {@const aberto = menu}
  <MenuContexto
    rotulo={t(dicio, 'fila.acoes-titulo', { titulo: tituloDoItem(aberto.entrada.item) })}
    titulo={tituloDoItem(aberto.entrada.item)}
    subtitulo={aberto.entrada.item.artista}
    itens={comAcoesRicas(
      entradasDoMenu(aberto.entrada, { indiceAtual: fila.indice, total: itens.length }, aberto.secao === 'historico' ? 'historico' : undefined, dicio),
      aberto.entrada.item,
      aberto.entrada.item.artistaId !== null && bloqueados.has(aberto.entrada.item.artistaId),
      dicio,
    )}
    x={aberto.x}
    y={aberto.y}
    aoAcionar={(id) => acionar(id, aberto)}
    aoFechar={() => {
      menu = null;
    }}
  />
{/if}

{#if fila.confirmandoLimpeza}
  <Dialogo
    titulo={t(dicio, 'fila.limpar-titulo')}
    descricao={descricaoLimpeza(itens.length)}
    consequenciaTitulo={t(dicio, 'fila.consequencia-titulo')}
    consequenciaTexto={t(dicio, 'fila.consequencia-texto')}
    textoConfirmar={t(dicio, 'fila.limpar')}
    tomConfirmar="perigo"
    aoConfirmar={() => void fila.limpar()}
    aoCancelar={() => fila.cancelarLimpeza()}
  />
{/if}

<style>
  .coluna {
    grid-column: 3;
    grid-row: var(--fila-linha, 1);
    z-index: var(--tl-z-dialog);
    display: block grid;
    grid-template-rows: minmax(0, 1fr);
    min-inline-size: 0;
    min-block-size: 0;
    padding-block-start: var(--recuo-topo-fila, 0);
    padding-block-end: var(--fila-recuo-inferior, var(--tl-space-sm));
    padding-inline-end: var(--tl-space-sm);
    overflow: clip;
  }

  .fila {
    display: block flex;
    flex-direction: column;
    inline-size: var(--tl-size-queue-panel);
    min-block-size: 0;
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: color-mix(
      in oklab,
      var(--tl-color-surface) 92%,
      var(--tl-color-background)
    );
    box-shadow: var(--tl-elevation-3);
    color: var(--tl-color-text-primary);
    overflow: hidden;
    contain: layout style;
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-queue-header);
    padding-inline: var(--tl-space-lg) var(--tl-space-sm);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .titulo {
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .contagem {
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .fechar {
    display: inline grid;
    place-items: center;
    margin-inline-start: auto;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .origem {
    display: block grid;
    gap: var(--tl-space-xxs);
    padding-inline: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .origem-rotulo,
  .secao-titulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .origem-nome {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .conteudo {
    flex: 1 1 auto;
    min-block-size: 0;
    padding-block: var(--tl-space-none) var(--tl-space-sm);
    padding-inline: var(--tl-space-sm);
    overflow: auto;
    overscroll-behavior: contain;
    container-type: size;
  }

  .trecho-ativo {
    min-block-size: 100cqb;
  }

  .secao {
    display: block grid;
    gap: var(--tl-space-xxs);
  }

  .secao-titulo {
    padding-inline: var(--tl-space-sm);
    padding-block: var(--tl-space-md) var(--tl-space-xs);
  }

  .lista {
    display: block grid;
    align-content: start;
    gap: var(--tl-space-xxs);
  }

  .item {
    position: relative;
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    contain: layout style;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-current='true'] {
      background-color: var(--tl-color-accent-tint);
      box-shadow: inset var(--tl-size-hairline) 0 0 var(--tl-color-accent);
      color: var(--tl-color-text-primary);
    }

    &[data-arrastada] {
      opacity: var(--tl-opacity-muted);
    }

    &[data-soltura]::before {
      content: '';
      position: absolute;
      inset-inline: var(--tl-space-sm);
      block-size: var(--tl-size-focus-ring);
      border-radius: var(--tl-radius-pill);
      background-color: var(--tl-color-accent);
      pointer-events: none;
    }

    &[data-soltura='antes']::before {
      inset-block-start: calc((var(--tl-space-xxs) + var(--tl-size-focus-ring)) / -2);
    }

    &[data-soltura='depois']::before {
      inset-block-end: calc((var(--tl-space-xxs) + var(--tl-size-focus-ring)) / -2);
    }

    &[data-fila-proxima] .tocar {
      cursor: grab;
    }
  }

  .fila[data-arrastando] .tocar {
    cursor: grabbing;
    user-select: none;
  }

  .tocar {
    display: block grid;
    grid-template-columns: var(--tl-size-cover-row) minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    min-inline-size: 0;
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    text-align: start;
    color: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &[aria-disabled='true'] {
      cursor: progress;
      opacity: var(--tl-opacity-disabled);
    }
  }

  .capa {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    overflow: hidden;
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
  }

  .capa-imagem {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .texto {
    display: block grid;
    min-inline-size: 0;
    gap: var(--tl-space-xxs);
  }

  .faixa-titulo {
    overflow: hidden;
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .faixa-artista {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .album,
  .acoes {
    display: inline grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .album {
    margin-inline-end: var(--tl-space-xxs);
  }

  .nota {
    padding-block: var(--tl-space-lg);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-body-small-size);
    text-align: center;
  }

  .erro {
    margin-block-end: var(--tl-space-sm);
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .rodape {
    display: block grid;
    gap: var(--tl-space-sm);
    padding-inline: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .acoes-rapidas {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
  }

  @media (width < 64rem) { /* token-pendente: limiar do painel sobreposto, pedir token ao talune-design */
    .fila {
      position: fixed;
      inset-block-start: var(--topo-painel-fila, var(--tl-space-lg));
      inset-block-end: calc(
        var(--reprodutor-altura, var(--tl-size-player-bar)) + var(--tl-space-md)
      );
      inset-inline-end: var(--tl-space-lg);
      inline-size: min(var(--tl-size-queue-panel), calc(100vi - var(--tl-space-xxl)));
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .fila {
      animation: abrir-fila var(--tl-motion-base) var(--tl-motion-easing-standard);
    }

    .item,
    .fechar,
    .tocar,
    .album,
    .acoes {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }

  @keyframes abrir-fila {
    from {
      transform: translateX(var(--tl-space-xxl));
      opacity: 0;
    }
  }
</style>
