<script lang="ts">
  import Botao from '../comum/Botao.svelte';
  import Icone from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import type { LetraPagina } from '../../lib/ipc/types';

  interface Propriedades {
    letra: LetraPagina | null;
    linhaAtiva: number;
    carregando: boolean;
    semFaixa: boolean;
    falha: boolean;
    aoFechar: () => void;
    aoBuscar: (atMs: number) => void;
    aoRecarregar: () => void;
  }

  let { letra, linhaAtiva, carregando, semFaixa, falha, aoFechar, aoBuscar, aoRecarregar }: Propriedades =
    $props();

  const dicio = $derived(dicionarioAtivo());
  const semRede = $derived(
    typeof navigator === 'undefined' ? false : navigator.onLine === false,
  );
  const temLinhas = $derived((letra?.lines.length ?? 0) > 0);

  let lista = $state<HTMLElement | null>(null);

  $effect(() => {
    const ativa = linhaAtiva;
    if (ativa < 0 || lista === null) return;
    if (
      typeof matchMedia !== 'undefined' &&
      matchMedia('(prefers-reduced-motion: reduce)').matches
    ) {
      return;
    }
    lista.querySelector('[data-linha-ativa]')?.scrollIntoView({ block: 'center' });
  });
</script>

<aside class="letras" aria-label={t(dicio, 'letras.titulo')}>
  <header class="topo">
    <h2 class="titulo">{t(dicio, 'letras.titulo')}</h2>
    {#if letra?.synced && temLinhas}
      <span class="sync">{t(dicio, 'letras.sync')}</span>
    {/if}
    <button
      type="button"
      class="fechar"
      aria-label={t(dicio, 'letras.fechar')}
      onclick={() => aoFechar()}
    >
      <Icone nome="fechar" tamanho="pequeno" />
    </button>
  </header>

  <div class="corpo" dir={letra?.rtl ? 'rtl' : 'ltr'} bind:this={lista}>
    {#if semFaixa}
      <p class="estado">{t(dicio, 'letras.nada')}</p>
      <p class="estado-menor">{t(dicio, 'letras.nada-corpo')}</p>
    {:else if carregando}
      <p class="estado" role="status">{t(dicio, 'carregando')}</p>
    {:else if falha}
      {#if semRede}
        <p class="estado">{t(dicio, 'letras.offline')}</p>
      {:else}
        <p class="estado" role="alert">{t(dicio, 'letras.falha')}</p>
      {/if}
      <Botao variante="secundario" aoClicar={() => aoRecarregar()}>
        {t(dicio, 'tentar-de-novo')}
      </Botao>
    {:else if letra?.instrumental}
      <p class="estado">{t(dicio, 'letras.instrumental')}</p>
    {:else if letra === null || letra.lines.length === 0}
      <p class="estado">{t(dicio, 'letras.vazia')}</p>
    {:else}
      <ol class="linhas">
        {#each letra.lines as linha, indice (indice)}
          {@const ativa = indice === linhaAtiva}
          <li>
            {#if linha.atMs !== null}
              <button
                type="button"
                class="linha"
                class:ativa
                aria-current={ativa ? 'true' : undefined}
                aria-label={t(dicio, 'letras.buscar')}
                data-linha-ativa={ativa ? '' : undefined}
                onclick={() => linha.atMs !== null && aoBuscar(linha.atMs)}
              >
                {linha.text}
              </button>
            {:else}
              <p class="linha" class:ativa data-linha-ativa={ativa ? '' : undefined}>
                {linha.text}
              </p>
            {/if}
          </li>
        {/each}
      </ol>
      {#if letra.provider}
        <p class="fonte">{letra.provider}</p>
      {/if}
    {/if}
  </div>
</aside>

<style>
  .letras {
    inline-size: 360px; /* token-pendente: largura do painel de letras pedida no plano de telas */
    max-inline-size: 100%;
    border-inline-start: var(--tl-size-hairline) solid var(--tl-color-border);
    background-color: var(--tl-color-surface);
    color: var(--tl-color-text-primary);
  }

  .topo {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .titulo {
    margin: var(--tl-space-none);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .sync {
    padding-block: var(--tl-space-none);
    padding-inline: var(--tl-space-xs);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-overlay-selected);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .fechar {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    margin-inline-start: auto;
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

  .corpo {
    display: block grid;
    gap: var(--tl-space-sm);
    align-content: start;
    max-block-size: var(--tl-size-lyrics-panel);
    overflow-block: auto;
    padding: var(--tl-space-md);
  }

  .linhas {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: var(--tl-space-none);
    padding: var(--tl-space-none);
    list-style: none;
  }

  .linha {
    inline-size: 100%;
    margin: var(--tl-space-none);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-none);
    border: none;
    background: none;
    opacity: var(--tl-opacity-muted);
    color: inherit;
    font-size: var(--tl-type-body-size);
    text-align: start;

    &:is(button) {
      cursor: pointer;

      &:hover {
        opacity: 1;
      }

      &:focus-visible {
        outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
        outline-offset: var(--tl-size-focus-offset);
      }
    }
  }

  .linha.ativa {
    opacity: 1;
    font-weight: var(--tl-type-weight-semibold);
  }

  .estado {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-align: center;
  }

  .estado-menor {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-align: center;
  }

  .fonte {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-align: center;
  }

  @media (prefers-reduced-motion: no-preference) {
    .linha {
      transition:
        opacity var(--tl-motion-fast) var(--tl-motion-easing-standard),
        translate var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }

    .linha.ativa {
      translate: var(--tl-space-xxs) var(--tl-space-none);
    }
  }
</style>
