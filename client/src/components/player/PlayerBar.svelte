<script lang="ts">
  import type { VarianteTocador } from '../../lib/ipc/modoTocador.svelte';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import BotaoIcone from './BotaoIcone.svelte';
  import Controles from './Controles.svelte';
  import { estadoCaixa } from './estadoCaixa';
  import FaixaAtual from './FaixaAtual.svelte';
  import Progresso from './Progresso.svelte';
  import SeloQualidade from './SeloQualidade.svelte';
  import Volume from './Volume.svelte';

  interface Propriedades {
    variante?: VarianteTocador;
  }

  let { variante = 'compacta' }: Propriedades = $props();

  const tocador = getTocador();
  const vazio = $derived(tocador.faixaId === '');
  const estado = $derived(estadoCaixa(tocador.faixaId));
</script>

<div
  class="tocador"
  data-variante={variante}
  data-estado={estado}
  aria-busy={tocador.buffering}
  {@attach () => {
    const parar = tocador.assinarEventos();
    void tocador.atualizar();
    let quadro = 0;
    const bater = () => {
      tocador.baterRelogio();
      quadro = requestAnimationFrame(bater);
    };
    quadro = requestAnimationFrame(bater);
    return () => {
      cancelAnimationFrame(quadro);
      parar();
    };
  }}
>
  <div class="zona">
    <FaixaAtual trackId={tocador.faixaId} origem={tocador.origem} />
    <BotaoIcone
      rotulo="Tocar biblioteca embaralhada"
      nome="tocar"
      foco="tocador-biblioteca"
      destaque
      desabilitado={tocador.ocupadoBiblioteca}
      motivo="Buscando biblioteca…"
      aoAcionar={() => void tocador.tocarBibliotecaEmbaralhada()}
    />
  </div>
  <div class="centro">
    <Controles
      tocando={tocador.tocando}
      podeTransportar={!vazio}
      embaralhado={tocador.embaralhado}
      aoAlternar={() => void tocador.alternarReproducao()}
      aoAnterior={() => void tocador.anterior()}
      aoProxima={() => void tocador.proxima()}
      aoEmbaralhar={() => void tocador.alternarEmbaralhamento()}
    />
    <Progresso
      exibicaoMs={tocador.exibicaoMs}
      duracaoMs={tocador.duracaoMs}
      fracao={tocador.fracao}
      desabilitado={vazio}
      aoPedir={(fracao) => tocador.pedirSeekVisual(fracao)}
      aoConfirmar={(fracao) => tocador.confirmarSeek(fracao)}
      aoCancelar={() => tocador.cancelarSeek()}
    />
    {#if tocador.erro}
      <p class="erro" role="alert">{tocador.erro}</p>
    {/if}
  </div>
  <div class="lateral">
    <BotaoIcone
      rotulo="Letra"
      nome="letra"
      foco="tocador-letra"
      desabilitado
      motivo="Letra chega quando o resultado vier tipado"
      aoAcionar={() => {}}
    />
    <BotaoIcone
      rotulo="Fila"
      nome="fila"
      foco="tocador-fila"
      desabilitado
      motivo="Painel de fila ainda não está nesta entrega"
      aoAcionar={() => {}}
    />
    <BotaoIcone
      rotulo="Dispositivo"
      nome="dispositivo"
      foco="tocador-dispositivo"
      desabilitado
      motivo="Seletor de dispositivo ainda não está nesta entrega"
      aoAcionar={() => {}}
    />
    <Volume
      nivel={tocador.volume}
      travado={tocador.volumeTravado}
      conhecido={tocador.volumeConhecido}
      erro={tocador.erroVolume}
      aoDefinir={(nivel) => void tocador.definirVolume(nivel)}
    />
    <SeloQualidade rotulo={null} />
  </div>
</div>

<style>
  .tocador {
    container: tocador / inline-size;
    display: block grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.6fr) minmax(0, 1fr);
    align-items: center;
    gap: max(var(--tl-space-xs), 2cqi);
    min-block-size: var(--tl-size-player-bar);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-lg);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
    background: color-mix(in oklab, var(--tl-color-surface) 76%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-1);
  }

  .tocador[data-variante='completa'] {
    position: relative;
    inline-size: 100%;
    max-inline-size: var(--tl-size-content-max);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background: color-mix(in oklab, var(--tl-color-surface) 88%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-3);
    pointer-events: auto;
  }

  @media (prefers-reduced-motion: no-preference) {
    .tocador[data-variante='completa'] {
      transition:
        max-inline-size var(--tl-motion-slow) var(--tl-motion-easing-standard),
        min-block-size var(--tl-motion-slow) var(--tl-motion-easing-standard);
    }
  }

  .tocador[data-variante='completa'][data-estado='idle'] {
    grid-template-columns: minmax(0, 1fr);
    max-inline-size: calc(var(--tl-size-content-max) / 4);
    min-block-size: var(--tl-size-mini-player);
    padding-block: var(--tl-space-xs);
  }

  .tocador[data-variante='completa'][data-estado='idle']:not(:has(.erro)) .centro,
  .tocador[data-variante='completa'][data-estado='idle'] .lateral {
    display: none;
  }

  .zona {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .lateral {
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .centro {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-align: center;
    text-wrap: pretty;
  }
</style>
