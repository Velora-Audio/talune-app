<script lang="ts">
  import { onMount } from 'svelte';
  import { authLogout, authStatus } from '../lib/ipc/commands';

  let logada = $state(false);
  let ocupada = $state(false);
  let mensagem = $state('');

  onMount(() => {
    authStatus()
      .then((estado) => {
        logada = estado.signedIn;
      })
      .catch(() => {
        logada = false;
      });
  });

  async function sair() {
    if (ocupada) return;
    ocupada = true;
    mensagem = '';
    try {
      await authLogout();
      logada = false;
    } catch {
      mensagem = 'Não foi possível sair. Tente novamente.';
    } finally {
      ocupada = false;
    }
  }
</script>

<section class="rota" aria-labelledby="settings-title">
  <h1 id="settings-title" data-focus-key="route-settings" tabindex="-1">Configurações</h1>

  <div class="bloco">
    <h2 class="titulo">Sessão</h2>
    {#if logada}
      <p class="texto">Conta conectada ao TIDAL neste aparelho.</p>
      <button type="button" class="botao" onclick={sair} disabled={ocupada}>
        {ocupada ? 'Saindo…' : 'Sair'}
      </button>
    {:else}
      <p class="texto">Nenhuma conta conectada.</p>
      <a class="botao" href="#/auth">Entrar com TIDAL</a>
    {/if}
    {#if mensagem}
      <p class="alerta" role="status">{mensagem}</p>
    {/if}
  </div>

  <p class="nota-rota">As demais configurações ainda não foram implementadas.</p>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
    max-inline-size: 40rem;
  }

  .nota-rota {
    color: var(--tl-color-text-secondary);
  }

  .bloco {
    display: block grid;
    gap: var(--tl-space-md);
    padding: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface);
    box-shadow: var(--tl-elevation-2);
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-heading);
    font-weight: var(--tl-type-weight-semibold);
  }

  .texto {
    color: var(--tl-color-text-secondary);
  }

  .botao {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-explore-chip);
    padding-inline: var(--tl-space-md);
    border-radius: var(--tl-radius-pill);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    color: var(--tl-color-text-primary);
    text-align: center;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
    }
  }

  .alerta {
    color: var(--tl-color-text-secondary);
  }
</style>
