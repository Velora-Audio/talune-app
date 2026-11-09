<script lang="ts">
  import { onMount } from 'svelte';
  import CacheCapas from '../components/configuracoes/CacheCapas.svelte';
  import CapasAnimadas from '../components/configuracoes/CapasAnimadas.svelte';
  import QualidadeReproducao from '../components/configuracoes/QualidadeReproducao.svelte';
  import { authLogout, authStatus } from '../lib/ipc/commands';
  import { preferenciasDeCapa } from '../lib/ipc/preferenciasDeCapa.svelte';
  import { efeitos } from '../lib/janela/efeitos.svelte';
  import { plataforma } from '../lib/janela/plataforma.svelte';
  import {
    modoTocador,
    VARIANTES_TOCADOR,
    type VarianteTocador,
  } from '../lib/ipc/modoTocador.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  const ROTULOS: Record<VarianteTocador, string> = {
    completa: 'Pill flutuante',
    compacta: 'Barra no rodapé',
  };

  const tocador = getTocador();

  let logada = $state(false);
  let ocupada = $state(false);
  let mensagem = $state('');

  onMount(() => {
    void preferenciasDeCapa.carregar();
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

  function persistirModo(): void {
    modoTocador.definir(modoTocador.variante);
  }

  type SelecaoEfeitos = 'ligado' | 'desligado';

  let selecaoEfeitos: SelecaoEfeitos = $state(efeitos.ligado ? 'ligado' : 'desligado');

  function persistirEfeitos(): void {
    efeitos.definir(selecaoEfeitos === 'ligado');
    plataforma.aplicarMaterial();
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

  <div class="bloco">
    <h2 class="titulo">Reprodução</h2>
    <QualidadeReproducao
      qualidadePedida={tocador.qualidadePedida}
      rotuloAtual={tocador.qualidadeRotulo}
      erro={tocador.erroQualidade}
      aoEscolher={(qualidade) => tocador.definirQualidade(qualidade)}
    />
  </div>

  <div class="bloco">
    <h2 class="titulo">Capas</h2>
    <CapasAnimadas
      qualidade={preferenciasDeCapa.qualidade}
      animadas={preferenciasDeCapa.animadas}
      erro={preferenciasDeCapa.erro}
      aoEscolherQualidade={(qualidade) => preferenciasDeCapa.definirQualidade(qualidade)}
      aoAlternarAnimadas={(ligada) => preferenciasDeCapa.definirAnimadas(ligada)}
    />
    <CacheCapas />
  </div>

  <div class="bloco">
    <h2 class="titulo">Exibir</h2>
    <div class="campo">
      <label class="rotulo" for="modo-tocador">Modo do tocador</label>
      <select
        id="modo-tocador"
        class="escolha"
        bind:value={modoTocador.variante}
        onchange={persistirModo}
      >
        {#each VARIANTES_TOCADOR as variante (variante)}
          <option value={variante}>{ROTULOS[variante]}</option>
        {/each}
      </select>
    </div>
    <p class="texto">
      A pill acompanha a rolagem sobre o conteúdo; a barra compacta ocupa o rodapé.
    </p>
  </div>

  <div class="bloco">
    <h2 class="titulo">Efeitos de transparência</h2>
    <div class="campo">
      <label class="rotulo" for="efeitos-transparencia">Material da janela e do player</label>
      <select
        id="efeitos-transparencia"
        class="escolha"
        bind:value={selecaoEfeitos}
        onchange={persistirEfeitos}
      >
        <option value="ligado">Ligado</option>
        <option value="desligado">Desligado</option>
      </select>
    </div>
    <p class="texto">
      Ligado aplica o material da plataforma: Mica no Windows e LiquidGlass no Apple. Desligado deixa
      o fundo sólido, como no navegador.
    </p>
  </div>

  <p class="nota-rota">As demais configurações ainda não foram implementadas.</p>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
    max-inline-size: 40rem; /* token-pendente: largura vira token do design na fatia de settings */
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

  .campo {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .rotulo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
  }

  .escolha {
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    @media (pointer: coarse) {
      min-block-size: var(--tl-size-control-height-mobile);
    }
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
