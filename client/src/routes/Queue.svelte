<script lang="ts">
  import { onMount } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import Botao from '../components/comum/Botao.svelte';
  import Icone from '../components/Icone.svelte';
  import MenuContexto from '../components/comum/MenuContexto.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { comAcoesRicas } from '../components/fila/PainelFila.svelte';
  import { entradasDoMenu } from '../components/fila/menuFaixa';
  import { tituloDoItem, type EntradaFila, type FilaPainel, type ItemFila } from '../lib/fila/filaPainel.svelte';
  import { filaPainel } from '../lib/fila/filaPainelInstancia';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import {
    queueBlockArtist,
    queueRestore,
    queueSkipOccurrence,
    queueUnblockArtist,
  } from '../lib/ipc/commands';

  interface MenuAberto {
    entrada: EntradaFila;
    x: number;
    y: number;
  }

  let { fila = filaPainel }: { fila?: FilaPainel } = $props();

  const dicio = $derived(dicionarioAtivo());
  const itens = $derived(fila.itens);
  const entradas = $derived<EntradaFila[]>(
    itens.map((faixa, indice) => ({ item: faixa, indice, chave: `${faixa.id}#${indice}` })),
  );

  let menu = $state<MenuAberto | null>(null);
  let erroRica = $state<string | null>(null);
  const bloqueados = new SvelteSet<string>();

  onMount(() => {
    void fila.iniciar();
  });

  function rotuloTocar(item: ItemFila): string {
    const artista = item.artista ?? '';
    const titulo = tituloDoItem(item, dicio);
    return artista === ''
      ? t(dicio, 'fila.tocar-simples', { titulo })
      : t(dicio, 'fila.tocar-com-artista', { titulo, artista });
  }

  function abrirMenu(evento: MouseEvent, entrada: EntradaFila): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLElement)) return;
    const caixa = alvo.getBoundingClientRect();
    menu = { entrada, x: caixa.left, y: caixa.bottom };
  }

  function acionar(id: string, aberto: MenuAberto): void {
    const { entrada } = aberto;
    if (id === 'tocar') void fila.tocar(entrada.indice);
    else if (id === 'remover') void fila.remover(entrada.indice);
    else if (id === 'bloquear-artista') void alternarBloqueio(entrada.item, true);
    else if (id === 'desbloquear-artista') void alternarBloqueio(entrada.item, false);
  }

  async function pularOcorrencia(): Promise<void> {
    erroRica = null;
    try {
      await queueSkipOccurrence();
      await fila.carregar();
    } catch {
      erroRica = t(dicio, 'fila.rica.erro');
    }
  }

  async function restaurarFila(): Promise<void> {
    erroRica = null;
    try {
      await queueRestore();
      await fila.carregar();
    } catch {
      erroRica = t(dicio, 'fila.rica.erro');
    }
  }

  async function alternarBloqueio(item: ItemFila, bloquear: boolean): Promise<void> {
    if (item.artistaId === null) return;
    erroRica = null;
    try {
      if (bloquear) {
        await queueBlockArtist(item.artistaId, item.artista);
        bloqueados.add(item.artistaId);
      } else {
        await queueUnblockArtist(item.artistaId, item.artista);
        bloqueados.delete(item.artistaId);
      }
      await fila.carregar();
    } catch {
      erroRica = t(dicio, 'fila.rica.erro');
    }
  }
</script>

<section class="rota" aria-labelledby="queue-title">
  <header class="topo">
    <h1 id="queue-title" data-focus-key="route-queue" tabindex="-1">{t(dicio, 'fila.titulo')}</h1>
    {#if itens.length > 0}
      <div class="acoes">
        <Botao variante="secundario" desabilitado={fila.ocupada} aoClicar={() => void pularOcorrencia()}>
          {t(dicio, 'fila.rica.pular')}
        </Botao>
        <Botao variante="secundario" desabilitado={fila.ocupada} aoClicar={() => void restaurarFila()}>
          {t(dicio, 'fila.rica.restaurar')}
        </Botao>
      </div>
    {/if}
  </header>

  {#if erroRica !== null}
    <p class="erro" role="alert">{erroRica}</p>
  {/if}
  {#if fila.erro !== null}
    <p class="erro" role="alert">{fila.erro}</p>
  {/if}

  {#if fila.carregando && itens.length === 0}
    <p class="nota" role="status">{t(dicio, 'fila.carregando')}</p>
  {:else if itens.length === 0}
    <Vazio titulo={t(dicio, 'fila.vazia-titulo')} corpo={t(dicio, 'fila.vazia-corpo')} glifo="fila" />
  {:else}
    <ol class="lista">
      {#each entradas as entrada (entrada.chave)}
        {@const item = entrada.item}
        {@const atual = entrada.indice === fila.indice}
        {@const futura = entrada.indice > fila.indice}
        {@const acoes = comAcoesRicas(
          entradasDoMenu(entrada, { indiceAtual: fila.indice, total: itens.length }, undefined, dicio),
          item,
          item.artistaId !== null && bloqueados.has(item.artistaId),
          dicio,
        )}
        <li class="linha" aria-current={atual ? 'true' : undefined}>
          <button
            type="button"
            class="tocar"
            aria-label={rotuloTocar(item)}
            aria-disabled={fila.ocupada ? 'true' : undefined}
            onclick={() => void fila.tocar(entrada.indice)}
          >
            <span class="texto">
              <span class="faixa-titulo">{tituloDoItem(item, dicio)}</span>
              {#if item.artista !== null}
                <span class="faixa-artista">{item.artista}</span>
              {/if}
            </span>
          </button>
          {#if futura}
            <button
              type="button"
              class="remover"
              data-fila-remover={entrada.indice}
              aria-label={t(dicio, 'fila.menu.remover')}
              onclick={() => void fila.remover(entrada.indice)}
            >
              <Icone nome="fechar" tamanho="pequeno" />
            </button>
          {/if}
          {#if acoes.length > 0}
            <button
              type="button"
              class="menu"
              aria-label={t(dicio, 'fila.acoes-para', { titulo: tituloDoItem(item, dicio) })}
              aria-haspopup="menu"
              aria-expanded={menu?.entrada.chave === entrada.chave}
              onclick={(evento) => abrirMenu(evento, entrada)}
            >
              <Icone nome="reticencias-arredondadas" tamanho="pequeno" />
            </button>
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</section>

{#if menu !== null}
  {@const aberto = menu}
  <MenuContexto
    rotulo={t(dicio, 'fila.acoes-titulo', { titulo: tituloDoItem(aberto.entrada.item, dicio) })}
    titulo={tituloDoItem(aberto.entrada.item, dicio)}
    subtitulo={aberto.entrada.item.artista}
    itens={comAcoesRicas(
      entradasDoMenu(aberto.entrada, { indiceAtual: fila.indice, total: itens.length }, undefined, dicio),
      aberto.entrada.item,
      aberto.entrada.item.artistaId !== null && bloqueados.has(aberto.entrada.item.artistaId),
      dicio,
    )}
    x={aberto.x}
    y={aberto.y}
    aoAcionar={(id) => acionar(id, aberto)}
    aoFechar={() => {
      menu = null;
    }}
  />
{/if}

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
    max-inline-size: var(--tl-size-content-max);
  }

  .topo {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  .acoes {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }

  .nota {
    color: var(--tl-color-text-secondary);
  }

  .lista {
    display: block grid;
    gap: var(--tl-space-xxs);
    margin: var(--tl-space-none);
    padding: var(--tl-space-none);
    list-style: none;
  }

  .linha {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);

    &[aria-current='true'] {
      background-color: var(--tl-color-overlay-selected);
    }
  }

  .tocar {
    flex: 1 1 auto;
    min-inline-size: var(--tl-space-none);
    padding: var(--tl-space-none);
    border: none;
    background: none;
    color: inherit;
    text-align: start;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .texto {
    display: block grid;
    gap: var(--tl-space-none);
  }

  .faixa-titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .faixa-artista {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
  }

  .remover,
  .menu {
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
</style>
