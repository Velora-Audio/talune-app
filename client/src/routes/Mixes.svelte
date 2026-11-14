<script module lang="ts">
  import type { Dicionario } from '../lib/i18n/dicionario';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import { mensagemDoErro } from '../lib/ipc/falha';
  import type { CatalogDetailItem, CatalogDetailPage } from '../lib/ipc/types';

  export interface SecaoMixes {
    id: string;
    titulo: string;
    itens: CatalogDetailItem[];
    cursor: string | null;
    total: number | null;
  }

  export function rotaDoMix(id: string): string {
    return `/detail/${encodeURIComponent(id)}?tipo=playlist`;
  }

  export function descreverErroMixes(
    erro: unknown,
    dicio?: Dicionario,
    reserva = 'Não foi possível carregar os mixes.',
  ): string {
    return mensagemDoErro(erro, dicio ? t(dicio, 'mixes.falha') : reserva);
  }

  export function secoesDeMixes(pagina: CatalogDetailPage): SecaoMixes[] {
    return pagina.sections.map((secao) => ({
      id: secao.id,
      titulo: secao.title,
      itens: [...secao.items],
      cursor: secao.nextCursor,
      total: secao.total,
    }));
  }

  export function mesclarMixes(
    atuais: CatalogDetailItem[],
    novos: CatalogDetailItem[],
  ): CatalogDetailItem[] {
    const vistos = new Set(atuais.map((item) => item.id));
    return [...atuais, ...novos.filter((item) => !vistos.has(item.id))];
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Cartao from '../components/comum/Cartao.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { catalogPlaylist, collectionMixes } from '../lib/ipc/commands';
  import { codigoDoErro, engineIndisponivel } from '../lib/ipc/falha';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import type { CatalogImageTemplate } from '../lib/ipc/types';
  import { origemDaColecao } from '../lib/tocador/origem';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  const LIMITE = 20;

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());

  let secoes = $state<SecaoMixes[]>([]);
  let imagens = $state<CatalogImageTemplate | null>(null);
  let carregando = $state(true);
  let erro = $state<string | null>(null);
  let offline = $state(false);
  let exigeLogin = $state(false);
  let carregandoMais = $state<string | null>(null);
  let erroMais = $state<{ secao: string; mensagem: string } | null>(null);
  let pedidoAtual = 0;

  const vazia = $derived(!carregando && erro === null && secoes.every((secao) => secao.itens.length === 0));

  $effect(() => {
    if (exigeLogin) sessaoAuth.encerrar();
  });

  onMount(() => {
    void carregarPrimeira();
  });

  async function carregarPrimeira(): Promise<void> {
    const pedido = ++pedidoAtual;
    carregando = true;
    erro = null;
    offline = false;
    exigeLogin = false;
    erroMais = null;
    try {
      const pagina = await collectionMixes({ limit: LIMITE });
      if (pedido !== pedidoAtual) return;
      secoes = secoesDeMixes(pagina);
      imagens = pagina.images;
    } catch (falha) {
      if (pedido !== pedidoAtual) return;
      if (codigoDoErro(falha) === 'unauthorized') {
        exigeLogin = true;
      } else {
        erro = descreverErroMixes(falha, dicio);
        offline = engineIndisponivel(falha, erro);
      }
    } finally {
      if (pedido === pedidoAtual) carregando = false;
    }
  }

  async function carregarMais(secaoId: string): Promise<void> {
    const secao = secoes.find((atual) => atual.id === secaoId);
    const cursor = secao?.cursor ?? null;
    if (!secao || cursor === null || carregandoMais !== null) return;
    const pedido = pedidoAtual;
    carregandoMais = secaoId;
    erroMais = null;
    try {
      const pagina = await collectionMixes({ cursor });
      if (pedido !== pedidoAtual) return;
      const continuacao = pagina.sections.find((atual) => atual.id === secaoId) ?? pagina.sections[0] ?? null;
      const itens = mesclarMixes(secao.itens, continuacao?.items ?? []);
      secoes = secoes.map((atual) =>
        atual.id === secaoId
          ? { ...atual, itens, cursor: continuacao?.nextCursor ?? null, total: continuacao?.total ?? atual.total }
          : atual,
      );
      if (pagina.images) imagens = pagina.images;
    } catch (falha) {
      if (pedido === pedidoAtual) {
        erroMais = { secao: secaoId, mensagem: descreverErroMixes(falha, dicio) };
      }
    } finally {
      if (pedido === pedidoAtual) carregandoMais = null;
    }
  }

  function abrir(item: CatalogDetailItem): void {
    location.hash = `#${rotaDoMix(item.id)}`;
  }

  async function tocar(item: CatalogDetailItem): Promise<void> {
    try {
      const pagina = await catalogPlaylist(item.id);
      const faixas = pagina.sections
        .flatMap((secao) => secao.items)
        .filter((faixa) => faixa.type === 'track');
      const ids = faixas.map((faixa) => faixa.id).filter((id) => id.length > 0);
      const origem = origemDaColecao('playlist', item.id, item.title);
      if (!(await tocador.tocarLista(ids, 0, origem))) abrir(item);
    } catch {
      abrir(item);
    }
  }
</script>

<section class="rota" aria-labelledby="mixes-title">
  <h1 id="mixes-title" class="tl-visualmente-oculto" data-focus-key="route-library-mixes" tabindex="-1">{t(dicio, 'mixes.titulo')}</h1>

  <a class="ver-colecoes" href="#/library">{t(dicio, 'mixes.verColecoes')}</a>

  {#if carregando && secoes.length === 0}
    <Esqueleto variante="grade" rotulo={t(dicio, 'mixes.esqueleto')} quantidade={8} />
  {:else if exigeLogin}
    <article class="convite" aria-labelledby="mixes-convite">
      <p class="convite-chamada">{t(dicio, 'mixes.convite.chamada')}</p>
      <div class="convite-corpo">
        <h2 id="mixes-convite" class="convite-titulo">{t(dicio, 'mixes.convite.titulo')}</h2>
        <p class="convite-texto">{t(dicio, 'mixes.convite.texto')}</p>
        <a class="convite-acao" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
      </div>
    </article>
  {:else if erro}
    <Falha
      mensagem={erro}
      offline={offline}
      aoTentarDeNovo={() => void carregarPrimeira()}
    />
  {:else if vazia}
    <Vazio
      titulo={t(dicio, 'mixes.vazio.titulo')}
      corpo={t(dicio, 'mixes.vazio.corpo')}
    />
  {:else}
    {#each secoes as secao (secao.id)}
      <section class="secao" aria-label={secao.titulo}>
        <h2 class="secao-titulo">{secao.titulo}</h2>

        {#if secao.itens.length === 0}
          <Vazio
            titulo={t(dicio, 'mixes.secao.vazia')}
            corpo={t(dicio, 'mixes.secao.semMixes')}
          />
        {:else}
          <div class="grade" aria-label={secao.titulo}>
            {#each secao.itens as item (item.id)}
              <Cartao
                titulo={item.title}
                subtitulo={item.subtitle}
                imagemId={item.imageId}
                images={imagens}
                tipo="playlist"
                explicito={item.explicit}
                aoAbrir={() => abrir(item)}
                aoTocar={() => void tocar(item)}
              />
            {/each}
          </div>
        {/if}

        {#if erroMais?.secao === secao.id}
          <Falha
            mensagem={erroMais.mensagem}
            aoTentarDeNovo={() => void carregarMais(secao.id)}
          />
        {/if}

        {#if secao.cursor}
          <div class="mais">
            <Botao desabilitado={carregandoMais === secao.id} aoClicar={() => void carregarMais(secao.id)}>
              {carregandoMais === secao.id ? t(dicio, 'carregando') : t(dicio, 'carregar-mais')}
            </Botao>
          </div>
        {/if}
      </section>
    {/each}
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

  .ver-colecoes {
    justify-self: start;
    color: var(--tl-color-accent);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);

    &:hover,
    &:focus-visible {
      color: var(--tl-color-accent-bright);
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

  .secao {
    display: block grid;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .secao-titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-title-small-size);
    line-height: var(--tl-type-title-small-line-height);
    text-wrap: pretty;
  }

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    inline-size: 100%;
    min-inline-size: 0;
  }

  .mais {
    display: block flex;
    justify-content: center;
    padding-block-start: var(--tl-space-sm);
  }

  @media (pointer: coarse) {
    .convite-acao {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .convite-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
