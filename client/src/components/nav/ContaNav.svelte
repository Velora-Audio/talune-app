<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  interface Propriedades {
    logada: boolean;
    nome?: string | null;
  }

  let { logada, nome = null }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const rotuloEntrar = $derived(t(dicio, 'nav.conta.entrar'));
  const rotuloConta = $derived(t(dicio, 'nav.conta.conta'));
  let inicial = $derived(nome?.trim().slice(0, 1).toUpperCase() ?? '');
  let temNome = $derived(logada && (nome?.trim().length ?? 0) > 0);
</script>

{#snippet entrar()}
  <a class="entrar" href="#/auth">{rotuloEntrar}</a>
{/snippet}

{#snippet avatar()}
  <a class="avatar" href="#/settings" aria-label={rotuloConta} title={nome ?? undefined}>
    <span class="inicial" aria-hidden="true">{inicial}</span>
    <span class="nome">{nome}</span>
  </a>
{/snippet}

<div class="conta">
  {#if !logada}
    {@render entrar()}
  {:else if temNome}
    {@render avatar()}
  {:else}
    <button type="button" class="conta-neutra" disabled>{rotuloConta}</button>
  {/if}
</div>

<style>
  .conta {
    display: block flex;
    align-items: center;
  }

  .entrar,
  .avatar,
  .conta-neutra {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-control-height-desktop);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    text-wrap: pretty;
  }

  .entrar,
  .avatar {
    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }
  }

  .entrar {
    padding-inline: var(--tl-space-md);
  }

  .avatar {
    gap: var(--tl-space-xs);
    padding-inline: var(--tl-space-xs) var(--tl-space-md);
  }

  .inicial {
    display: inline flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--tl-size-control-height-desktop);
    block-size: var(--tl-size-control-height-desktop);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-secondary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .nome {
    max-inline-size: 16ch;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .conta-neutra {
    padding-inline: var(--tl-space-md);
    color: var(--tl-color-text-muted);

    &:disabled {
      cursor: default;
      opacity: var(--tl-opacity-muted);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .entrar,
    .avatar {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
