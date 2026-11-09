<script lang="ts">
  import Icone from '../Icone.svelte';
  import Botao from '../comum/Botao.svelte';
  import Dialogo from '../comum/Dialogo.svelte';
  import Vazio from '../comum/Vazio.svelte';
  import { formatarDuracao, formatarNumero } from '../comum/LinhaFaixa.svelte';
  import { falhaDeCapa } from '../../lib/ipc/capaFalha';
  import { urlDaCapa } from '../../lib/ipc/capas';
  import { deveAlternarFila } from '../../lib/fila/atalhoFila';
  import {
    descricaoLimpeza,
    rotuloContagem,
    rotuloOrigem,
    tituloDoItem,
    type FilaPainel,
    type ItemFila,
  } from '../../lib/fila/filaPainel.svelte';
  import { filaPainel } from '../../lib/fila/filaPainelInstancia';
  import { proximoIndiceFoco, SELETOR_FOCAVEL } from '../../lib/fila/focoPainel';

  interface Propriedades {
    fila?: FilaPainel;
  }

  let { fila = filaPainel }: Propriedades = $props();

  const id = $props.id();
  const TAMANHO_CAPA = 80;

  let painel = $state<HTMLElement | null>(null);

  const itens = $derived(fila.itens);
  const atual = $derived(itens[fila.indice] ?? null);
  const contagem = $derived(rotuloContagem(itens.length));
  const origem = $derived(rotuloOrigem(fila.origem));
  const anuncio = $derived(
    fila.carregando && itens.length === 0
      ? 'Carregando fila'
      : atual === null
        ? 'Fila vazia'
        : `Tocando agora: ${tituloDoItem(atual)}`,
  );

  function rotuloTocar(item: ItemFila): string {
    const artista = item.artista ?? '';
    const titulo = tituloDoItem(item);
    return artista === '' ? `Tocar ${titulo}` : `Tocar ${titulo}, ${artista}`;
  }

  function montar(no: HTMLElement) {
    const anterior = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    painel = no;
    const inicial = no.querySelector<HTMLElement>('[data-foco-inicial]') ?? no;
    inicial.focus();
    return () => {
      painel = null;
      if (anterior?.isConnected) anterior.focus();
    };
  }

  function foraDoPainel(alvo: EventTarget | null): boolean {
    if (!(alvo instanceof Node)) return true;
    if (painel?.contains(alvo)) return false;
    if (alvo instanceof Element && alvo.closest('[data-focus-key="tocador-fila"]')) return false;
    return true;
  }

  function aoApontarFora(evento: PointerEvent): void {
    if (!fila.aberta || fila.confirmandoLimpeza) return;
    if (foraDoPainel(evento.target)) fila.fechar();
  }

  function prenderFoco(evento: KeyboardEvent): void {
    if (painel === null) return;
    const focaveis = [...painel.querySelectorAll<HTMLElement>(SELETOR_FOCAVEL)];
    if (focaveis.length === 0) {
      evento.preventDefault();
      painel.focus();
      return;
    }
    const ativo = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const destino = proximoIndiceFoco(
      focaveis.length,
      ativo === null ? -1 : focaveis.indexOf(ativo),
      evento.shiftKey,
    );
    if (destino === null) return;
    evento.preventDefault();
    focaveis[destino]?.focus();
  }

  function aoTeclar(evento: KeyboardEvent): void {
    if (fila.confirmandoLimpeza) return;
    if (!fila.aberta) {
      if (deveAlternarFila(evento)) {
        evento.preventDefault();
        void fila.abrir();
      }
      return;
    }
    if (evento.defaultPrevented) return;
    if (evento.key === 'Escape' || deveAlternarFila(evento)) {
      evento.preventDefault();
      fila.fechar();
      return;
    }
    if (evento.key === 'Tab') prenderFoco(evento);
  }
</script>

<svelte:window onpointerdown={aoApontarFora} onkeydown={aoTeclar} />

{#if fila.aberta}
  <div
    class="fila"
    role="dialog"
    aria-modal="false"
    aria-labelledby={`${id}-titulo`}
    tabindex="-1"
    {@attach montar}
  >
    <header class="cabecalho">
      <h2 class="titulo" id={`${id}-titulo`}>Fila</h2>
      <span class="contagem">{contagem}</span>
      <button
        type="button"
        class="fechar"
        data-foco-inicial
        data-focus-key="fila-fechar"
        aria-label="Fechar fila"
        onclick={() => fila.fechar()}
      >
        <Icone nome="fechar" tamanho="pequeno" />
      </button>
    </header>

    {#if origem !== null}
      <div class="origem">
        <p class="origem-rotulo">Tocando de</p>
        <p class="origem-nome">{origem}</p>
      </div>
    {/if}

    <p class="tl-visualmente-oculto" aria-live="polite" aria-atomic="true">{anuncio}</p>

    <div class="conteudo">
      {#if fila.erro !== null}
        <p class="erro" role="alert">{fila.erro}</p>
      {/if}

      {#if fila.carregando && itens.length === 0}
        <p class="nota" role="status">Carregando fila…</p>
      {:else if itens.length === 0}
        <Vazio
          titulo="Fila vazia"
          corpo="Toque uma faixa para montar a fila."
          glifo="fila"
        />
      {:else}
        <ol class="lista">
          {#each itens as item, indice (`${item.id}-${indice}`)}
            {@const capa = urlDaCapa(item.images, item.imagemId, TAMANHO_CAPA)}
            {@const duracao = formatarDuracao(item.duracaoMs)}
            <li class="item" aria-current={indice === fila.indice ? 'true' : undefined}>
              <button
                type="button"
                class="tocar"
                aria-label={rotuloTocar(item)}
                disabled={fila.ocupada}
                onclick={() => void fila.tocar(indice)}
              >
                <span class="posicao" aria-hidden="true">{formatarNumero(indice + 1)}</span>
                <span class="capa" aria-hidden="true">
                  {#if capa}
                    <img
                      class="capa-imagem"
                      src={capa}
                      alt=""
                      loading="lazy"
                      {@attach falhaDeCapa(capa)}
                    />
                  {:else}
                    <Icone nome="musica" tamanho="pequeno" />
                  {/if}
                </span>
                <span class="texto">
                  <span class="faixa-titulo">{tituloDoItem(item)}</span>
                  {#if item.artista !== null}
                    <span class="faixa-artista">{item.artista}</span>
                  {/if}
                </span>
                {#if duracao !== null}
                  <span class="duracao">{duracao}</span>
                {/if}
              </button>
              {#if item.albumId !== null}
                <a
                  class="album"
                  href={`#/detail/${encodeURIComponent(item.albumId)}?tipo=album&faixa=${encodeURIComponent(item.id)}`}
                  aria-label={`Abrir álbum de ${tituloDoItem(item)}`}
                  title="Abrir álbum"
                >
                  <Icone nome="chevron" tamanho="pequeno" />
                </a>
              {/if}
            </li>
          {/each}
        </ol>
      {/if}
    </div>

    <footer class="rodape">
      {#if itens.length > 0}
        <Botao
          variante="secundario"
          desabilitado={fila.ocupada}
          aoClicar={() => fila.pedirLimpeza()}
        >
          Limpar fila
        </Botao>
      {/if}
    </footer>
  </div>
{/if}

{#if fila.confirmandoLimpeza}
  <Dialogo
    titulo="Limpar fila?"
    descricao={descricaoLimpeza(itens.length)}
    consequenciaTitulo="A fila fica vazia e a reprodução para."
    consequenciaTexto="Você pode montar outra fila a partir de um álbum, de uma playlist ou da busca."
    textoConfirmar="Limpar fila"
    tomConfirmar="perigo"
    aoConfirmar={() => void fila.limpar()}
    aoCancelar={() => fila.cancelarLimpeza()}
  />
{/if}

<style>
  .fila {
    position: fixed;
    inset-block-start: var(--topo-painel-fila, var(--tl-space-lg));
    inset-block-end: calc(var(--reprodutor-altura, var(--tl-size-player-bar)) + var(--tl-space-md));
    inset-inline-end: var(--tl-space-lg);
    z-index: var(--tl-z-overlay);
    display: block flex;
    flex-direction: column;
    inline-size: min(var(--tl-size-queue-panel), calc(100vi - var(--tl-space-xxl)));
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: color-mix(in oklab, var(--tl-color-surface) 88%, var(--tl-color-background));
    color: var(--tl-color-text-primary);
    box-shadow: var(--tl-elevation-3);
    overflow: hidden;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-block-size: var(--tl-size-queue-header);
    padding-inline: var(--tl-space-lg) var(--tl-space-sm);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .titulo {
    font-size: var(--tl-type-body-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .contagem {
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .fechar {
    display: inline grid;
    place-items: center;
    margin-inline-start: auto;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .origem {
    display: block grid;
    gap: var(--tl-space-xxs);
    padding-inline: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    border-block-end: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .origem-rotulo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .origem-nome {
    overflow: hidden;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .conteudo {
    flex: 1 1 auto;
    min-block-size: 0;
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-sm);
    overflow: auto;
    overscroll-behavior: contain;
  }

  .lista {
    display: block grid;
    align-content: start;
    gap: var(--tl-space-xxs);
  }

  .item {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-current='true'] {
      background-color: var(--tl-color-accent-tint);
      box-shadow: inset var(--tl-size-hairline) 0 0 var(--tl-color-accent);
      color: var(--tl-color-text-primary);
    }
  }

  .tocar {
    display: block grid;
    grid-template-columns: auto var(--tl-size-cover-row) minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    min-inline-size: 0;
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    text-align: start;
    color: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }

    &:disabled {
      cursor: progress;
      opacity: var(--tl-opacity-disabled);
    }
  }

  .posicao {
    min-inline-size: var(--tl-space-xl);
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .capa {
    display: block grid;
    place-items: center;
    inline-size: var(--tl-size-cover-row);
    block-size: var(--tl-size-cover-row);
    overflow: hidden;
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-muted);
  }

  .capa-imagem {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .texto {
    display: block grid;
    min-inline-size: 0;
    gap: var(--tl-space-xxs);
  }

  .faixa-titulo {
    overflow: hidden;
    color: inherit;
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .faixa-artista {
    overflow: hidden;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .duracao {
    min-inline-size: var(--tl-space-xl);
    color: var(--tl-color-text-muted);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .album {
    display: inline grid;
    place-items: center;
    margin-inline-end: var(--tl-space-xxs);
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .nota {
    padding-block: var(--tl-space-lg);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-body-small-size);
    text-align: center;
  }

  .erro {
    margin-block-end: var(--tl-space-sm);
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .rodape {
    display: block grid;
    gap: var(--tl-space-sm);
    padding-inline: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  @media (prefers-reduced-motion: no-preference) {
    .item,
    .fechar,
    .tocar,
    .album {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
