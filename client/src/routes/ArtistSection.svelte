<script lang="ts">
  import { catalogArtist, catalogMore } from '../lib/ipc/commands';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import {
    SECAO_TOP_TRACKS,
    ehSecaoDeDiscografia,
    mesclarItens,
    rotuloDoTotal,
    tituloDaSecao,
  } from '../lib/discografia';
  import type {
    CatalogDetailItem,
    CatalogDetailSection,
    CatalogImageTemplate,
  } from '../lib/ipc/types';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import { origemDaSecao } from '../lib/tocador/origem';
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import LinhaFaixa from '../components/comum/LinhaFaixa.svelte';
  import Icone from '../components/Icone.svelte';
  import Vazio from '../components/comum/Vazio.svelte';

  interface EstadoDiscografia {
    carregando: boolean;
    erro: string | null;
    artista: string | null;
    secao: CatalogDetailSection | null;
    itens: CatalogDetailItem[];
    imagens: CatalogImageTemplate | null;
    cursor: string | null;
    total: number | null;
    carregandoMais: boolean;
    erroMais: string | null;
  }

  let { params }: { params?: { id?: string; secao?: string } } = $props();

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());

  function estadoInicial(): EstadoDiscografia {
    return {
      carregando: true,
      erro: null,
      artista: null,
      secao: null,
      itens: [],
      imagens: null,
      cursor: null,
      total: null,
      carregandoMais: false,
      erroMais: null,
    };
  }

  function descreverErro(erro: unknown): string {
    if (typeof erro === 'object' && erro !== null) {
      const mensagem = (erro as { message?: unknown }).message;
      if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
        return mensagem;
      }
    }
    return t(dicio, 'discografia.falha');
  }

  let estado = $state<EstadoDiscografia>(estadoInicial());
  let sentinela: HTMLElement | null = $state(null);
  let selecionada: string | null = $state(null);
  let pedidoAtual = 0;

  const rotaId = $derived(params?.id?.trim() ?? '');
  const secaoId = $derived(params?.secao?.trim() ?? '');
  const secaoValida = $derived(ehSecaoDeDiscografia(secaoId));
  const ehLista = $derived(secaoId === SECAO_TOP_TRACKS);
  const titulo = $derived(
    tituloDaSecao(secaoId, estado.secao?.title, estado.artista ?? 'Artista'),
  );
  const totalTexto = $derived(rotuloDoTotal(secaoId, estado.total));
  const voltarTexto = $derived(
    estado.artista
      ? t(dicio, 'discografia.voltar.artista', { artista: estado.artista })
      : t(dicio, 'voltar-artista'),
  );

  async function carregar(): Promise<void> {
    if (!rotaId) {
      estado = {
        ...estadoInicial(),
        carregando: false,
        erro: t(dicio, 'discografia.semId'),
      };
      return;
    }

    if (!secaoValida) {
      estado = {
        ...estadoInicial(),
        carregando: false,
      };
      return;
    }

    const pedido = ++pedidoAtual;
    estado = estadoInicial();

    try {
      const pagina = await catalogArtist(rotaId);
      if (pedido !== pedidoAtual) return;
      const secao = pagina.sections.find((atual) => atual.id === secaoId) ?? null;
      estado.artista = pagina.item?.title ?? null;
      estado.imagens = pagina.images;
      estado.secao = secao;
      estado.itens = secao?.items ?? [];
      estado.cursor = secao?.nextCursor ?? null;
      estado.total = secao?.total ?? null;
      estado.carregando = false;
    } catch (erro) {
      if (pedido !== pedidoAtual) return;
      estado.erro = descreverErro(erro);
      estado.carregando = false;
    }
  }

  async function carregarMais(): Promise<void> {
    const cursor = estado.cursor;
    if (!cursor || estado.carregando || estado.carregandoMais) return;

    estado.carregandoMais = true;
    estado.erroMais = null;

    try {
      const pagina = await catalogMore(cursor);
      const secao =
        pagina.sections.find((atual) => atual.id === secaoId) ?? pagina.sections[0] ?? null;
      estado.itens = mesclarItens(estado.itens, secao?.items ?? []);
      estado.cursor = secao?.nextCursor ?? null;
      estado.total = secao?.total ?? estado.total;
    } catch (erro) {
      estado.erroMais = descreverErro(erro);
    } finally {
      estado.carregandoMais = false;
    }
  }

  async function reproduzirFaixas(lista: CatalogDetailItem[], indice: number): Promise<void> {
    const alvo = lista[indice];
    if (alvo && alvo.id === tocador.faixaId) {
      await tocador.alternarReproducao();
      return;
    }
    await tocador.tocarLista(
      lista.map((faixa) => faixa.id),
      indice,
      origemDaSecao(estado.secao?.title ?? titulo),
    );
  }

  function abrirAlbum(item: CatalogDetailItem): void {
    location.hash = `#/detail/${item.id}?tipo=album`;
  }

  $effect(() => {
    void rotaId;
    void secaoId;
    selecionada = null;
    void carregar();
  });

  $effect(() => {
    const alvo = sentinela;
    const cursor = estado.cursor;
    const ocupado = estado.carregando || estado.carregandoMais;
    if (!alvo || !cursor || ocupado) return;
    if (typeof IntersectionObserver === 'undefined') return;

    const observador = new IntersectionObserver(
      (entradas) => {
        if (entradas.some((entrada) => entrada.isIntersecting)) {
          void carregarMais();
        }
      },
      { rootMargin: '200px' },
    );

    observador.observe(alvo);
    return () => observador.disconnect();
  });
</script>

<section class="rota" aria-labelledby="discografia-titulo" aria-busy={estado.carregando}>
  <a class="voltar" href={`#/detail/${rotaId}?tipo=artist`}>
    <Icone nome="voltar" tamanho="pequeno" />
    <span>{voltarTexto}</span>
  </a>

  {#if estado.carregando}
    <div class="esqueleto" aria-hidden="true">
      <span class="esqueleto-titulo"></span>
      <span class="esqueleto-total"></span>
      <div class="esqueleto-grade">
        {#each [0, 1, 2, 3, 4, 5, 6, 7] as n (n)}
          <span class="esqueleto-cartao"></span>
        {/each}
      </div>
    </div>
    <p class="tl-visualmente-oculto" role="status">{t(dicio, 'discografia.carregando')}</p>
  {:else if estado.erro}
    <div role="alert">
      <Vazio
        tom="erro"
        titulo={t(dicio, 'discografia.erro.titulo')}
        corpo={estado.erro}
        acaoRotulo={t(dicio, 'tentar-de-novo')}
        aoAcao={() => void carregar()}
      />
    </div>
  {:else if !secaoValida || !estado.secao}
    <Vazio
      titulo={t(dicio, 'discografia.naoEncontrada')}
      corpo={t(dicio, 'discografia.naoEncontrada.corpo')}
      acaoRotulo={t(dicio, 'voltar-artista')}
      aoAcao={() => {
        location.hash = `#/detail/${rotaId}?tipo=artist`;
      }}
    />
  {:else}
    <header class="cabecalho">
      <h1 id="discografia-titulo" class="titulo">{titulo}</h1>
      {#if totalTexto}
        <p class="total">{totalTexto}</p>
      {/if}
    </header>

    {#if estado.itens.length === 0}
      <Vazio
        titulo={t(dicio, 'nada-por-aqui')}
        corpo={t(dicio, 'discografia.vazio.corpo')}
        acaoRotulo={t(dicio, 'voltar-artista')}
        aoAcao={() => {
          location.hash = `#/detail/${rotaId}?tipo=artist`;
        }}
      />
    {:else if ehLista}
      <div class="lista">
        {#each estado.itens as faixa, indice (faixa.id)}
          <LinhaFaixa
            id={faixa.id}
            titulo={faixa.title}
            numero={null}
            artista={estado.artista}
            album={faixa.subtitle}
            imagemId={faixa.imageId}
            images={estado.imagens}
            duracaoMs={faixa.durationMs}
            colunas={true}
            tier={faixa.qualityTier}
            artistaId={rotaId}
            explicito={faixa.explicit}
            tocando={tocador.faixaId === faixa.id && tocador.tocando}
            selecionada={faixa.id === selecionada}
            aoTocar={() => void reproduzirFaixas(estado.itens, indice)}
            aoSelecionar={(id) => {
              selecionada = id;
            }}
          />
        {/each}
      </div>
    {:else}
      <div class="grade">
        {#each estado.itens as item (item.id)}
          <Cartao
            titulo={item.title}
            subtitulo={item.subtitle}
            imagemId={item.imageId}
            images={estado.imagens}
            tipo={item.type}
            tier={item.qualityTier}
            artistaId={item.artistId}
            explicito={item.explicit}
            aoAbrir={() => abrirAlbum(item)}
          />
        {/each}
      </div>
    {/if}

    {#if estado.cursor}
      <footer class="rodape">
        {#if estado.erroMais}
          <div class="erro-mais" role="alert">
            <p class="erro-texto">{estado.erroMais}</p>
            <Botao variante="secundario" aoClicar={() => void carregarMais()}>
              {t(dicio, 'tentar-de-novo')}
            </Botao>
          </div>
        {/if}

        <Botao
          variante="secundario"
          desabilitado={estado.carregandoMais}
          aoClicar={() => void carregarMais()}
        >
          {estado.carregandoMais ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
        </Botao>

        {#if estado.carregandoMais}
          <div class="esqueleto-mais" aria-hidden="true">
            {#each [0, 1, 2, 3] as n (n)}
              <span class="esqueleto-cartao"></span>
            {/each}
          </div>
          <p class="tl-visualmente-oculto" role="status">{t(dicio, 'discografia.maisItens')}</p>
        {/if}

        <span class="sentinela" bind:this={sentinela} aria-hidden="true"></span>
      </footer>
    {/if}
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

  .voltar {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xxs);
    justify-self: start;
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

  .cabecalho {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-heading);
    font-weight: var(--tl-type-weight-bold);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    text-wrap: balance;
  }

  .total {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-variant-numeric: tabular-nums;
  }

  .grade,
  .esqueleto-grade,
  .esqueleto-mais {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
  }

  .esqueleto {
    display: block grid;
    gap: var(--tl-space-md);
  }

  .esqueleto-titulo {
    inline-size: min(100%, calc(var(--tl-space-xxxl) * 8));
    block-size: var(--tl-space-xl);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-total {
    inline-size: calc(var(--tl-space-xxxl) * 3);
    block-size: var(--tl-space-md);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .esqueleto-cartao {
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
  }

  .lista {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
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

  .esqueleto-mais {
    inline-size: 100%;
  }

  .sentinela {
    display: block flow;
    inline-size: 100%;
    block-size: var(--tl-size-hairline);
  }

  @media (prefers-reduced-motion: no-preference) {
    .voltar {
      transition: color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
