<script lang="ts">
  import Botao from './Botao.svelte';
  import Icone from '../Icone.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';

  interface Propriedades {
    link: string;
    embed: string;
    aberto: boolean;
    aoFechar: () => void;
  }

  let { link, embed, aberto, aoFechar }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const idBase = $props.id();

  let caixa = $state<HTMLElement | null>(null);
  let copiado = $state(false);

  function aoTeclar(evento: KeyboardEvent): void {
    if (!aberto || evento.defaultPrevented) return;
    if (evento.key === 'Escape') {
      evento.preventDefault();
      aoFechar();
    }
  }

  function aoClicarFundo(evento: MouseEvent): void {
    if (evento.target !== caixa) return;
    aoFechar();
  }

  async function copiar(texto: string): Promise<void> {
    copiado = false;
    try {
      if (typeof navigator !== 'undefined' && navigator.clipboard) {
        await navigator.clipboard.writeText(texto);
        copiado = true;
      }
    } catch {
      copiado = false;
    }
    aoFechar();
  }

  function focar(botao: HTMLButtonElement) {
    botao.focus();
  }
</script>

<svelte:window onkeydown={aoTeclar} />

{#if aberto}
  <div
    class="camada"
    role="dialog"
    aria-modal="true"
    aria-labelledby={`${idBase}-titulo`}
    tabindex="-1"
    onclick={aoClicarFundo}
    onkeydown={aoTeclar}
    bind:this={caixa}
  >
    <div class="modal">
      <header class="topo">
        <h2 class="titulo" id={`${idBase}-titulo`}>{t(dicio, 'share.titulo')}</h2>
        <button
          type="button"
          class="fechar"
          aria-label={t(dicio, 'share.fechar')}
          onclick={() => aoFechar()}
          {@attach focar}
        >
          <Icone nome="fechar" tamanho="pequeno" />
        </button>
      </header>
      <p class="nota">{t(dicio, 'share.nota')}</p>
      <div class="linha">
        <label class="campo">
          <span class="tl-visualmente-oculto">{t(dicio, 'share.link')}</span>
          <input class="link" type="text" value={link} readonly onclick={(evento) => evento.currentTarget.select()} />
        </label>
        <Botao variante="primario" aoClicar={() => void copiar(link)}>
          {copiado ? t(dicio, 'share.copiado') : t(dicio, 'share.copiar')}
        </Botao>
      </div>
      <Botao variante="secundario" aoClicar={() => void copiar(embed)} >
        {t(dicio, 'share.incorporar')}
      </Botao>
    </div>
  </div>
{/if}

<style>
  .camada {
    position: fixed;
    inset: 0;
    z-index: var(--tl-z-dialog);
    display: block grid;
    place-items: center;
    padding: var(--tl-space-lg);
    background: color-mix(in oklab, var(--tl-color-scrim) 68%, transparent);
  }

  .modal {
    display: block grid;
    gap: var(--tl-space-md);
    inline-size: 345px; /* token-pendente: largura do modal de compartilhar pedida no plano de telas */
    max-inline-size: 100%;
    padding: var(--tl-space-lg);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface);
    box-shadow: var(--tl-elevation-3);
    color: var(--tl-color-text-primary);
  }

  .topo {
    display: block flex;
    align-items: start;
    justify-content: space-between;
    gap: var(--tl-space-sm);
  }

  .titulo {
    margin: var(--tl-space-none);
    font-size: var(--tl-type-subheading-size);
    font-weight: var(--tl-type-subheading-weight);
    line-height: var(--tl-type-subheading-line-height);
    text-wrap: balance;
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

  .nota {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    white-space: pre-line;
  }

  .linha {
    display: block flex;
    gap: var(--tl-space-sm);
  }

  .campo {
    flex: 1 1 auto;
    min-inline-size: var(--tl-space-none);
  }

  .link {
    inline-size: 100%;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    text-overflow: ellipsis;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .modal {
      animation: entrar var(--tl-motion-base) var(--tl-motion-easing-standard);
    }

    @keyframes entrar {
      from {
        opacity: 0;
        transform: translateY(var(--tl-space-md));
      }
    }
  }
</style>
