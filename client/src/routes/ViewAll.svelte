<script lang="ts">
  import { untrack } from 'svelte';
  import { router } from 'svelte-spa-router';
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import type { ItemTrilho } from '../components/comum/Trilho.svelte';
  import { catalogMore } from '../lib/ipc/commands';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import { engineIndisponivel, mensagemDoErro } from '../lib/ipc/falha';
  import type { CatalogImageTemplate } from '../lib/ipc/types';
  import {
    destinoDoItem,
    itemDaListagem,
    lerVerTudo,
    mesclarListagem,
    secaoDoCursor,
  } from '../lib/verTudo';
  import { estadoHome } from './Home.svelte';

  interface EstadoListagem {
    carregando: boolean;
    carregandoMais: boolean;
    erro: string | null;
    offline: boolean;
    erroMais: string | null;
    itens: ItemTrilho[];
    imagens: CatalogImageTemplate | null;
    cursor: string | null;
  }

  function estadoInicial(): EstadoListagem {
    return {
      carregando: true,
      carregandoMais: false,
      erro: null,
      offline: false,
      erroMais: null,
      itens: [],
      imagens: null,
      cursor: null,
    };
  }

  let estado = $state<EstadoListagem>(estadoInicial());
  let sentinela: HTMLElement | null = $state(null);
  let pedidoAtual = 0;

  const dicio = $derived(dicionarioAtivo());
  const alvo = $derived(lerVerTudo(router.querystring));

  function descreverFalha(erro: unknown): string {
    return mensagemDoErro(erro, t(dicio, 'ver-tudo.falha'));
  }

  function abrir(item: ItemTrilho): void {
    location.hash = destinoDoItem({ type: item.tipo, id: item.id, albumId: item.albumId });
  }

  function abrirArtista(artistaId: string): void {
    location.hash = destinoDoItem({ type: 'artist', id: artistaId });
  }

  async function carregarMais(): Promise<void> {
    const cursor = estado.cursor;
    if (cursor === null || estado.carregandoMais) return;

    const pedido = pedidoAtual;
    estado.carregandoMais = true;
    estado.erroMais = null;

    try {
      const pagina = await catalogMore(cursor);
      if (pedido !== pedidoAtual) return;
      const secao = pagina.sections[0] ?? null;
      estado.itens = mesclarListagem(estado.itens, (secao?.items ?? []).map(itemDaListagem));
      estado.imagens = pagina.images ?? estado.imagens;
      estado.cursor = secao?.nextCursor && secao.nextCursor !== cursor ? secao.nextCursor : null;
      estado.carregando = false;
    } catch (falha) {
      if (pedido !== pedidoAtual) return;
      const mensagem = descreverFalha(falha);
      if (estado.itens.length === 0) {
        estado.erro = mensagem;
        estado.offline = engineIndisponivel(falha, mensagem);
      } else {
        estado.erroMais = mensagem;
      }
      estado.carregando = false;
    } finally {
      if (pedido === pedidoAtual) estado.carregandoMais = false;
    }
  }

  function iniciar(cursor: string | null): void {
    pedidoAtual += 1;
    const semente = secaoDoCursor(estadoHome.pagina?.sections, cursor);
    estado = {
      ...estadoInicial(),
      carregando: cursor !== null && (semente?.items.length ?? 0) === 0,
      itens: (semente?.items ?? []).map(itemDaListagem),
      imagens: semente ? (estadoHome.pagina?.images ?? null) : null,
      cursor,
    };
    void carregarMais();
  }

  $effect(() => {
    const cursor = alvo.cursor;
    untrack(() => iniciar(cursor));
  });

  $effect(() => {
    const ponto = sentinela;
    const cursor = estado.cursor;
    const ocupado = estado.carregando || estado.carregandoMais || estado.erroMais !== null;
    if (!ponto || cursor === null || ocupado) return;
    if (typeof IntersectionObserver === 'undefined') return;

    const observador = new IntersectionObserver(
      (entradas) => {
        if (entradas.some((entrada) => entrada.isIntersecting)) {
          void carregarMais();
        }
      },
      { rootMargin: '200px' },
    );

    observador.observe(ponto);
    return () => observador.disconnect();
  });
</script>

<section class="rota" aria-labelledby="ver-tudo-title" aria-busy={estado.carregando}>
  <h1 id="ver-tudo-title" class="tl-visualmente-oculto" data-focus-key="route-view-all" tabindex="-1">{alvo.titulo}</h1>

  {#if alvo.cursor === null}
    <Vazio titulo={t(dicio, 'ver-tudo.semCursor.titulo')} corpo={t(dicio, 'ver-tudo.semCursor.corpo')} />
  {:else if estado.carregando}
    <Esqueleto variante="grade" rotulo={t(dicio, 'ver-tudo.esqueleto')} quantidade={8} />
  {:else if estado.erro}
    <Falha
      mensagem={estado.erro}
      offline={estado.offline}
      aoTentarDeNovo={() => iniciar(alvo.cursor)}
    />
  {:else if estado.itens.length === 0}
    <Vazio titulo={t(dicio, 'nada-por-aqui')} corpo={t(dicio, 'ver-tudo.vazio.corpo')} />
  {:else}
    <div class="grade">
      {#each estado.itens as item (item.id)}
        <Cartao
          titulo={item.titulo}
          subtitulo={item.subtitulo}
          imagemId={item.imagemId}
          images={estado.imagens}
          tipo={item.tipo}
          tier={item.tier}
          artistaId={item.artistaId}
          explicito={item.explicito}
          seloExtremo
          aoAbrir={() => abrir(item)}
          aoAbrirArtista={item.artistaId ? () => abrirArtista(item.artistaId!) : null}
        />
      {/each}
    </div>
  {/if}

  {#if estado.cursor !== null && !estado.carregando && !estado.erro}
    <footer class="rodape">
      {#if estado.erroMais}
        <div class="erro-mais" role="alert">
          <p class="erro-texto">{estado.erroMais}</p>
          <Botao variante="secundario" aoClicar={() => void carregarMais()}>{t(dicio, 'tentar-de-novo')}</Botao>
        </div>
      {:else}
        <Botao
          variante="secundario"
          desabilitado={estado.carregandoMais}
          aoClicar={() => void carregarMais()}
        >
          {estado.carregandoMais ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
        </Botao>
      {/if}

      <span class="sentinela" bind:this={sentinela} aria-hidden="true"></span>
    </footer>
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

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
  }

  .rodape {
    display: block grid;
    justify-items: center;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-xl);
  }

  .erro-mais {
    display: block grid;
    justify-items: center;
    gap: var(--tl-space-sm);
    text-align: center;
  }

  .erro-texto {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-body-small-size);
    text-wrap: pretty;
  }

  .sentinela {
    display: block flow;
    inline-size: 100%;
    block-size: var(--tl-size-hairline);
  }
</style>
