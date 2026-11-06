<script lang="ts">
  import Icone from '../Icone.svelte';

  interface Propriedades {
    logada: boolean;
  }

  let { logada }: Propriedades = $props();
</script>

{#snippet entrar()}
  <a class="entrar" href="#/auth">Entrar</a>
{/snippet}

{#snippet avatar()}
  <a class="avatar" href="#/settings" aria-label="Conta">
    <Icone nome="conta" />
  </a>
{/snippet}

<div class="conta">
  {#if logada}
    {@render avatar()}
  {/if}
  {#if !logada}
    {@render entrar()}
  {/if}
</div>

<style>
  .conta {
    display: block flex;
    align-items: center;
  }

  .entrar,
  .avatar {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    text-wrap: pretty;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }
  }

  .entrar {
    padding-inline: var(--tl-space-md);
  }

  .avatar {
    inline-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
    block-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
  }
</style>
