<script lang="ts">
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import BotaoIcone from './BotaoIcone.svelte';
  import Controles from './Controles.svelte';
  import { estadoCaixa } from './estadoCaixa';
  import FaixaAtual from './FaixaAtual.svelte';
  import Progresso from './Progresso.svelte';
  import SeloQualidade from './SeloQualidade.svelte';
  import Volume from './Volume.svelte';

  interface Propriedades {
    variante?: 'flutuante' | 'barra';
  }

  let { variante = 'barra' }: Propriedades = $props();

  const tocador = getTocador();
  const vazio = $derived(tocador.faixaId === '');
  const estado = $derived(estadoCaixa(tocador.tocando, tocador.faixaId));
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
      rotulo="Favoritar"
      nome="favorito"
      foco="tocador-favorito"
      desabilitado
      motivo="Favoritar chega com o contrato novo"
      aoAcionar={() => {}}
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
    background: var(--tl-color-surface);
  }

  .zona,
  .lateral {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .lateral {
    justify-content: end;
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
