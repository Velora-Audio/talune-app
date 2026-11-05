<script lang="ts">
  import { router } from 'svelte-spa-router';
  import { secoesVisiveis } from '../lib/navegacao';

  interface Propriedades {
    logada: boolean;
  }

  let { logada }: Propriedades = $props();

  const secoes = $derived(secoesVisiveis(logada));
  let aberta = $state(true);
  let navegacao: HTMLElement | undefined = $state(undefined);

  $effect(() => {
    navegacao?.addEventListener('keydown', moverFoco);
    return () => navegacao?.removeEventListener('keydown', moverFoco);
  });

  function alternarColecao(): void {
    aberta = !aberta;
  }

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
      (alvo) => alvo instanceof HTMLElement && alvo.tabIndex >= 0,
    );
    if (alvos.length === 0) {
      return;
    }
    evento.preventDefault();
    if (evento.key === 'Home') {
      (alvos[0] as HTMLElement).focus();
      return;
    }
    if (evento.key === 'End') {
      (alvos[alvos.length - 1] as HTMLElement).focus();
      return;
    }
    const atual = alvos.indexOf(document.activeElement as Element);
    const passo = evento.key === 'ArrowDown' ? 1 : -1;
    const proximo = (atual + passo + alvos.length) % alvos.length;
    (alvos[proximo] as HTMLElement).focus();
  }

  function rotaAtual(rota: string): 'page' | undefined {
    return router.location === rota ? 'page' : undefined;
  }
</script>

<aside class="lateral">
  <a class="marca" href="#/">Talune</a>
  <nav class="navegacao" aria-label="Principal" bind:this={navegacao}>
    <ul class="lista">
      {#each secoes.principal as destino (destino.rota + destino.rotulo)}
        <li>
          <a class="destino" href={'#' + destino.rota} aria-current={rotaAtual(destino.rota)}>
            {destino.rotulo}
          </a>
        </li>
      {/each}
    </ul>
    {#if secoes.colecao.length > 0}
      <h2 class="titulo-secao">
        <button
          type="button"
          class="gatilho"
          aria-expanded={aberta}
          aria-controls="painel-colecao"
          onclick={alternarColecao}
        >
          <span>Coleção</span>
          {#if aberta}
            <span class="seta" aria-hidden="true">▾</span>
          {:else}
            <span class="seta" aria-hidden="true">▸</span>
          {/if}
        </button>
      </h2>
      {#if aberta}
        <ul class="painel" id="painel-colecao" aria-label="Coleção">
          {#each secoes.colecao as destino (destino.rota + destino.rotulo)}
            <li>
              <a class="destino" href={'#' + destino.rota} aria-current={rotaAtual(destino.rota)}>
                {destino.rotulo}
              </a>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </nav>
  {#if !logada}
    <div class="rodape">
      <a class="destino" href="#/auth">Entrar</a>
    </div>
  {/if}
</aside>

<style>
  .lateral {
    position: sticky;
    inset-block-start: 0;
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-md);
    block-size: 100dvh;
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-md);
    overflow-block: auto;
    border-inline-end: var(--tl-size-hairline) solid var(--tl-color-border);
    background-color: var(--tl-color-background);
  }

  .marca {
    display: block flex;
    align-items: center;
    min-block-size: var(--tl-size-sidebar-row);
    padding-inline: var(--tl-space-sm);
    font-size: var(--tl-type-title-size);
    font-weight: var(--tl-type-title-weight);
    letter-spacing: var(--tl-type-title-tracking);
  }

  .navegacao {
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-xxs);
  }

  .lista {
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-xxs);
  }

  .titulo-secao {
    margin-block-start: var(--tl-space-sm);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    line-height: var(--tl-type-label-line-height);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
    color: var(--tl-color-text-secondary);
  }

  .destino {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-sidebar-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-body-small-weight);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-current='page'] {
      background-color: var(--tl-color-overlay-selected);
      color: var(--tl-color-text-primary);
      font-weight: var(--tl-type-weight-medium);
    }
  }

  .gatilho {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    min-block-size: var(--tl-size-sidebar-row);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: inherit;
    text-align: start;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }
  }

  .seta {
    color: var(--tl-color-text-muted);
  }

  .painel {
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-xxs);
    padding-inline-start: var(--tl-space-md);
  }

  .rodape {
    margin-block-start: auto;
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
    padding-block-start: var(--tl-space-sm);
    display: block flex;
    flex-direction: column;
    gap: var(--tl-space-xxs);
  }
</style>
