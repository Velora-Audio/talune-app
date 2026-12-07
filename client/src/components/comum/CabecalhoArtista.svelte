<script module lang="ts">
  import type { Dicionario } from '../../lib/i18n/dicionario';
  import { ptBR } from '../../lib/i18n/pt-BR';
  import { t as traduzir } from '../../lib/i18n/dicionario';
  export function formatarSeguidores(
    numero: number | null | undefined,
    dicio?: Dicionario | null,
  ): string | null {
    if (typeof numero !== 'number' || !Number.isFinite(numero) || numero <= 0) {
      return null;
    }
    const base = dicio ?? ptBR;
    if (numero >= 1_000_000) {
      const milhoes = (numero / 1_000_000).toFixed(1).replace('.0', '');
      return traduzir(base, 'comum.seguidores-mi', { x: milhoes });
    }
    if (numero >= 1_000) {
      const mil = Math.round(numero / 1_000);
      return traduzir(base, 'comum.seguidores-mil', { n: mil });
    }
    return traduzir(base, 'comum.seguidores', { n: numero });
  }
</script>

<script lang="ts">
  import Icone from '../Icone.svelte';
  import Botao from './Botao.svelte';
  import ModalCompartilhar from './ModalCompartilhar.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import type { CatalogImageTemplate } from '../../lib/ipc/types';

  interface Propriedades {
    nome: string;
    imagemId?: string | null;
    images?: CatalogImageTemplate | null;
    seguidores?: number | null;
    aoReproduzir: () => void;
    aoEmbaralhar?: (() => void) | null;
    aoSeguir?: (() => void) | null;
    seguindo?: boolean;
    seguirDesabilitado?: boolean;
    aoCompartilhar?: (() => void) | null;
    compartilharAberto?: boolean;
    linkCompartilhar?: string | null;
    aoFecharCompartilhar?: (() => void) | null;
    aoReportar?: (() => void) | null;
    aoAbrirMenu?: (() => void) | null;
  }

  let {
    nome,
    imagemId = null,
    images = null,
    seguidores = null,
    aoReproduzir,
    aoEmbaralhar = null,
    aoSeguir = null,
    seguindo = false,
    seguirDesabilitado = false,
    aoCompartilhar = null,
    compartilharAberto = false,
    linkCompartilhar = null,
    aoFecharCompartilhar = null,
    aoReportar = null,
    aoAbrirMenu = null,
  }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const seguidoresTexto = $derived(formatarSeguidores(seguidores, dicio));
  const avatarUrl = $derived(urlDaCapa(images, imagemId, 1280) ?? urlDaCapa(images, imagemId, 640));
</script>

<header class="cabecalho-artista" aria-label={t(dicio, 'comum.perfil-artista', { nome })}>
  {#if avatarUrl}
    <div class="hero-fundo" aria-hidden="true">
      <img class="hero-imagem" src={avatarUrl} alt="" {@attach falhaDeCapa(avatarUrl)} />
      <span class="hero-degrade"></span>
    </div>
  {/if}

  <div class="avatar-container">
    <div class="avatar" data-imagem-id={imagemId ?? undefined}>
      {#if avatarUrl}
        <img class="avatar-imagem" src={avatarUrl} alt="" {@attach falhaDeCapa(avatarUrl)} />
      {:else}
        <Icone nome="conta" />
      {/if}
    </div>
  </div>

  <div class="metadados">
    <span class="subtipo">{t(dicio, 'comum.subtipo-artista')}</span>

    <h1 class="nome">{nome}</h1>

    {#if seguidoresTexto}
      <p class="seguidores">{seguidoresTexto}</p>
    {/if}

    <div class="acoes">
      <Botao variante="primario" aoClicar={aoReproduzir}>
        <span class="conteudo-botao">
          <Icone nome="tocar" />
          <span>{t(dicio, 'comum.reproduzir')}</span>
        </span>
      </Botao>

      {#if aoEmbaralhar}
        <Botao variante="secundario" aoClicar={aoEmbaralhar}>
          <span class="conteudo-botao">
            <Icone nome="embaralhar" />
            <span>{t(dicio, 'comum.aleatorio')}</span>
          </span>
        </Botao>
      {/if}

      {#if aoSeguir}
        <Botao variante="secundario" desabilitado={seguirDesabilitado} aoClicar={aoSeguir}>
          <span>{t(dicio, seguindo ? 'comum.seguindo' : 'comum.seguir')}</span>
        </Botao>
      {/if}

      {#if aoCompartilhar}
        <button
          type="button"
          class="botao-acao"
          aria-label={t(dicio, 'comum.compartilhar-artista')}
          onclick={aoCompartilhar}
        >
          <Icone nome="explorar" />
        </button>
      {/if}

      {#if aoReportar}
        <button
          type="button"
          class="botao-acao"
          aria-label={t(dicio, 'comum.reportar')}
          onclick={aoReportar}
        >
          <Icone nome="aviso" />
        </button>
      {/if}

      {#if aoAbrirMenu}
        <button
          type="button"
          class="botao-acao"
          aria-label={t(dicio, 'comum.mais-opcoes-artista')}
          onclick={aoAbrirMenu}
        >
          <Icone nome="reticencias" />
        </button>
      {/if}
    </div>
  </div>

  {#if compartilharAberto && aoFecharCompartilhar}
    <ModalCompartilhar
      link={linkCompartilhar ?? ''}
      embed={`<iframe src="${linkCompartilhar ?? ''}"></iframe>`}
      aberto={compartilharAberto}
      aoFechar={aoFecharCompartilhar}
    />
  {/if}
</header>

<style>
  .cabecalho-artista {
    position: relative;
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: end;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
    min-block-size: clamp(calc(var(--tl-space-xxxl) * 6), 28vb, calc(var(--tl-space-xxxl) * 9));
    padding: var(--tl-space-xl);
    border-radius: var(--tl-radius-xl);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    overflow: hidden;
  }

  .hero-fundo {
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
  }

  .hero-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
    object-position: center 20%;
  }

  .hero-degrade {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(
        to top,
        var(--tl-color-background) 0%,
        color-mix(in oklab, var(--tl-color-background) 70%, transparent) 55%,
        color-mix(in oklab, var(--tl-color-background) 25%, transparent) 100%
      );
  }

  .avatar-container {
    position: relative;
    z-index: 1;
    inline-size: clamp(calc(var(--tl-space-xxxl) * 3), 16vi, calc(var(--tl-space-xxxl) * 4));
    min-inline-size: 0;
  }

  .avatar {
    position: relative;
    display: block grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
    overflow: hidden;
    box-shadow: var(--tl-elevation-2);
  }

  .avatar-imagem {
    display: block flow;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .metadados {
    position: relative;
    z-index: 1;
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .subtipo {
    color: var(--tl-color-accent);
    font-size: var(--tl-type-badge-size);
    font-weight: var(--tl-type-badge-weight);
    letter-spacing: var(--tl-type-badge-tracking);
    line-height: var(--tl-type-badge-line-height);
    text-transform: var(--tl-type-badge-transform);
  }

  .nome {
    color: var(--tl-color-text-primary);
    font-size: clamp(var(--tl-type-size-heading), 2.2rem + 1.2cqi, var(--tl-type-size-title));
    font-weight: var(--tl-type-weight-bold);
    line-height: 1.15;
    text-wrap: balance;
  }

  .seguidores {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-variant-numeric: tabular-nums;
  }

  .acoes {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-md);
    margin-block-start: var(--tl-space-sm);
  }

  .conteudo-botao {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .botao-acao {
    display: block grid;
    place-items: center;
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
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  @media (inline-size < 40rem) { /* token-pendente: breakpoint móvel */
    .cabecalho-artista {
      grid-template-columns: 1fr;
      justify-items: center;
      text-align: center;
    }

    .avatar-container {
      inline-size: calc(var(--tl-space-xxxl) * 4);
    }

    .acoes {
      justify-content: center;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao-acao {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }

</style>
