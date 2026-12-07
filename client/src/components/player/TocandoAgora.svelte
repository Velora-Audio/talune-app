<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { letraGet } from '../../lib/ipc/commands';
  import type { LetraPagina } from '../../lib/ipc/types';
  import { filaPainel } from '../../lib/fila/filaPainelInstancia';
  import { plataforma } from '../../lib/janela/plataforma.svelte';
  import type { TocadorDaTela } from '../../lib/tocador/tocandoAgora.svelte';
  import Icone from '../Icone.svelte';
  import ModalCompartilhar from '../comum/ModalCompartilhar.svelte';
  import PainelLetras from './PainelLetras.svelte';

  interface Propriedades {
    tocador: TocadorDaTela;
    aberta: boolean;
    aoFechar: () => void;
  }

  let { tocador, aberta, aoFechar }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const custom = $derived(plataforma.emTauri && plataforma.sistema === 'windows');
  const atual = $derived(
    tocador.foto !== null && tocador.foto.idFaixa === tocador.faixaId ? tocador.foto : null,
  );
  const capa = $derived(atual?.capaGrande ?? atual?.capa ?? null);

  let caixa = $state<HTMLElement | null>(null);
  let fundoSrc = $state<string | null>(null);
  let fundoAlbum = $state<string | null>(null);
  let letrasAbertas = $state(false);
  let letra = $state<LetraPagina | null>(null);
  let letraFaixa = $state<string | null>(null);
  let letraCarregando = $state(false);
  let letraFalhou = $state(false);
  let compartilharAberto = $state(false);
  let linkCompartilhar = $state('');
  let embedCompartilhar = $state('');

  $effect(() => {
    if (!aberta || !letrasAbertas) return;
    const faixa = tocador.faixaId;
    if (!faixa || faixa === letraFaixa) return;
    void carregarLetra(faixa);
  });

  async function carregarLetra(faixa: string): Promise<void> {
    letraFaixa = faixa;
    letra = null;
    letraFalhou = false;
    letraCarregando = true;
    const id = Number.parseInt(faixa, 10);
    if (Number.isNaN(id)) {
      letraCarregando = false;
      return;
    }
    try {
      const pagina = await letraGet(id);
      if (letraFaixa === faixa) letra = pagina;
    } catch {
      if (letraFaixa === faixa) {
        letra = null;
        letraFalhou = true;
      }
    } finally {
      if (letraFaixa === faixa) letraCarregando = false;
    }
  }

  function recarregarLetra(): void {
    if (!tocador.faixaId) return;
    void carregarLetra(tocador.faixaId);
  }

  function buscarNaLetra(atMs: number): void {
    if (tocador.duracaoMs <= 0) return;
    tocador.confirmarSeek(atMs / tocador.duracaoMs);
  }

  function abrirCompartilhar(): void {
    const faixa = tocador.faixaId;
    const albumId = atual?.albumId ?? null;
    const rota = albumId ? `#/detail/${albumId}?tipo=album&faixa=${faixa}` : '#/queue';
    const base =
      typeof window === 'undefined' ? '' : window.location.href.split('#')[0] ?? '';
    linkCompartilhar = `${base}${rota}`;
    embedCompartilhar = `<iframe src="${linkCompartilhar}"></iframe>`;
    compartilharAberto = true;
  }

  const linhaAtiva = $derived.by(() => {
    if (!letra?.synced) return -1;
    let ativa = -1;
    letra.lines.forEach((linha, indice) => {
      if (linha.atMs !== null && linha.atMs <= tocador.exibicaoMs) ativa = indice;
    });
    return ativa;
  });

  let versaoFundo = 0;

  $effect(() => {
    const proxima = capa;
    const album = atual?.albumId ?? null;
    const pedido = ++versaoFundo;
    if (!proxima) {
      fundoSrc = null;
      fundoAlbum = null;
      return;
    }
    if (fundoSrc !== null && album !== null && album === fundoAlbum) return;
    const imagem = new Image();
    imagem.onload = () => {
      if (pedido !== versaoFundo) return;
      fundoSrc = proxima;
      fundoAlbum = album;
    };
    imagem.src = proxima;
  });

  function focar(botao: HTMLButtonElement) {
    botao.focus();
  }

  function focaveis(): HTMLElement[] {
    const raizes = [caixa, document.querySelector<HTMLElement>('.reprodutor')];
    if (filaPainel.aberta) raizes.push(document.querySelector<HTMLElement>('[data-fila-painel]'));
    const nos = raizes.flatMap((raiz) =>
      raiz === null
        ? []
        : Array.from(
            raiz.querySelectorAll<HTMLElement>(
              'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])',
            ),
          ),
    );
    return nos.filter((no) => no.offsetParent !== null);
  }

  function prenderFoco(evento: KeyboardEvent): void {
    const lista = focaveis();
    const primeiro = lista[0];
    const ultimo = lista.at(-1);
    if (primeiro === undefined || ultimo === undefined) return;
    const ativo = document.activeElement;
    if (evento.shiftKey && ativo === primeiro) {
      evento.preventDefault();
      ultimo.focus();
      return;
    }
    if (!evento.shiftKey && ativo === ultimo) {
      evento.preventDefault();
      primeiro.focus();
    }
  }

  function escAlcanca(alvo: Element): boolean {
    return (
      (caixa !== null && caixa.contains(alvo)) ||
      alvo.closest('.reprodutor') !== null ||
      alvo.closest('[data-fila-painel]') !== null
    );
  }

  function aoTeclar(evento: KeyboardEvent): void {
    if (!aberta || evento.defaultPrevented) return;
    if (evento.key === 'Escape') {
      if (compartilharAberto) {
        evento.preventDefault();
        compartilharAberto = false;
        return;
      }
      if (letrasAbertas) {
        evento.preventDefault();
        letrasAbertas = false;
        return;
      }
      const ativo = document.activeElement;
      if (ativo !== null && !escAlcanca(ativo)) return;
      evento.preventDefault();
      aoFechar();
      return;
    }
    if (evento.key === 'Tab') prenderFoco(evento);
  }

  function aoClicarFundo(evento: MouseEvent): void {
    if (evento.target !== caixa) return;
    aoFechar();
  }
</script>

<svelte:window onkeydown={aoTeclar} />

{#if aberta}
  <div
    class="camada"
    role="dialog"
    aria-modal="true"
    aria-label={t(dicio, 'player.tocando-agora.titulo')}
    data-janela={custom ? 'custom' : 'nativa'}
    data-fila={filaPainel.aberta ? '' : undefined}
    tabindex="-1"
    onclick={aoClicarFundo}
    onkeydown={aoTeclar}
    bind:this={caixa}
  >
    <div class="fundo" aria-hidden="true">
      {#if fundoSrc}
        <img class="fundo-imagem" src={fundoSrc} alt="" />
      {/if}
      <div class="veu"></div>
    </div>

    <div class="topo">
      <button
        type="button"
        class="aba"
        aria-pressed={filaPainel.aberta}
        onclick={() => filaPainel.alternar()}
      >
        {t(dicio, 'fila.painel-rotulo')}
      </button>
      <button
        type="button"
        class="aba"
        aria-pressed={letrasAbertas}
        onclick={() => (letrasAbertas = !letrasAbertas)}
      >
        {t(dicio, 'player.tocando-agora.letras')}
      </button>
      <button type="button" class="aba" onclick={abrirCompartilhar}>
        {t(dicio, 'share.abrir')}
      </button>
      <button
        type="button"
        class="fechar"
        aria-label={t(dicio, 'player.tocando-agora.fechar')}
        onclick={() => aoFechar()}
        {@attach focar}
      >
        <Icone nome="minimizar" />
      </button>
    </div>

    <div class="painel">
      {#if letrasAbertas}
        <div class="letras-moldura">
          <PainelLetras
            letra={letra}
            linhaAtiva={linhaAtiva}
            carregando={letraCarregando}
            semFaixa={tocador.faixaId === ''}
            falha={letraFalhou}
            aoFechar={() => (letrasAbertas = false)}
            aoBuscar={buscarNaLetra}
            aoRecarregar={recarregarLetra}
          />
        </div>
      {/if}
      <div class="miolo">
        <div class="capa">
          {#if capa}
            {#key capa}
              <img class="capa-imagem" src={capa} alt="" {@attach falhaDeCapa(capa)} />
            {/key}
          {:else}
            <Icone nome="musica" tamanho="grande" />
          {/if}
        </div>
      </div>

      {#if tocador.erro}
        <p class="erro" role="alert">{tocador.erro}</p>
      {/if}
    </div>
    <ModalCompartilhar
      link={linkCompartilhar}
      embed={embedCompartilhar}
      aberto={compartilharAberto}
      aoFechar={() => (compartilharAberto = false)}
    />
  </div>
{/if}

<style>
  .camada {
    position: fixed;
    inset: 0;
    z-index: var(--tl-z-sheet);
    overflow: clip;
    overscroll-behavior: contain;
    background: transparent;
  }

  .fundo {
    position: fixed;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }

  .fundo-imagem {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
    filter: blur(var(--tl-size-player-blur)) saturate(1.3);
    scale: 1.2;
  }

  .veu {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(
        180deg,
        color-mix(in oklab, var(--tl-color-scrim) 68%, transparent),
        color-mix(in oklab, var(--tl-color-scrim) 90%, transparent) 55%,
        var(--tl-color-scrim)
      ),
      linear-gradient(
        180deg,
        color-mix(in oklab, var(--tl-color-now-playing-tint) 55%, transparent),
        transparent 70%
      );
  }

  .painel {
    --altura-miolo: calc(
      100dvb - var(--tl-size-top-bar) - var(--tl-size-player-bar) - var(--tl-space-xxl) -
        var(--tl-space-4xl)
    );
    position: relative;
    display: block grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: center;
    gap: var(--tl-space-xl);
    inline-size: 100%;
    max-inline-size: var(--tl-size-content-max);
    min-block-size: 100dvb;
    margin-inline: auto;
    padding-block-start: calc(var(--tl-size-top-bar) + var(--tl-space-lg));
    padding-block-end: calc(var(--tl-size-player-bar) + var(--tl-space-xl));
    padding-inline: var(--tl-size-page-padding);
  }

  @media (width >= 64rem) { /* token-pendente: limiar do painel em coluna, pedir token ao talune-design */
    .camada[data-fila] .painel {
      padding-inline-end: calc(var(--tl-size-queue-panel) + var(--tl-space-xl));
    }

    .camada[data-fila] .topo {
      padding-inline-end: calc(var(--tl-size-queue-panel) + var(--tl-space-lg));
    }
  }

  .topo {
    position: absolute;
    inset-block-start: var(--tl-size-player-action);
    inset-inline: var(--tl-space-none);
    z-index: var(--tl-z-sticky);
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-md);
    pointer-events: none;
  }

  .topo > * {
    pointer-events: auto;
  }

  .aba {
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);

    &:hover:not(:disabled) {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-pressed='true'] {
      border-color: transparent;
      background-color: var(--tl-color-text-primary);
      color: var(--tl-color-background);
    }

    &:disabled {
      color: var(--tl-color-text-muted);
      opacity: var(--tl-opacity-muted);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .fechar {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .miolo {
    --capa-lado: min(
      var(--tl-size-now-playing-cover),
      calc(var(--altura-miolo) * 0.63),
      100%
    );
    display: block grid;
    place-items: center;
    min-block-size: 0;
  }

  .capa {
    display: block grid;
    place-items: center;
    overflow: hidden;
    inline-size: var(--capa-lado);
    aspect-ratio: 1;
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface-raised);
    box-shadow: var(--tl-elevation-3);
    color: var(--tl-color-text-muted);
  }

  .capa-imagem {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-align: center;
    text-wrap: pretty;
  }

  @media (prefers-reduced-motion: no-preference) {
    .camada {
      animation: revelar var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }

    .painel {
      animation: entrar var(--tl-motion-base) var(--tl-motion-easing-standard);
    }

    .fundo-imagem {
      animation: derivar calc(var(--tl-motion-backdrop) * 24) ease-in-out infinite alternate;
    }

    .capa-imagem {
      animation: revelar var(--tl-motion-cover) var(--tl-motion-easing-standard);
    }

    @keyframes entrar {
      from {
        opacity: 0;
        translate: 0 var(--tl-space-md);
      }
    }

    @keyframes revelar {
      from {
        opacity: 0;
      }
    }

    @keyframes derivar {
      to {
        scale: 1.26;
      }
    }
  }

  .letras-moldura {
    display: block grid;
    justify-items: center;
  }
</style>
