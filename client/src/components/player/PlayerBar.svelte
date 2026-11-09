<script lang="ts">
  import type { VarianteTocador } from '../../lib/ipc/modoTocador.svelte';
  import type { PlaybackQuality } from '../../lib/ipc/types';
  import { filaPainel } from '../../lib/fila/filaPainelInstancia';
  import { plataforma } from '../../lib/janela/plataforma.svelte';
  import { efeitos } from '../../lib/janela/efeitos.svelte';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import { tierConhecido } from '../../lib/tocador/qualidades';
  import BotaoIcone from './BotaoIcone.svelte';
  import Controles from './Controles.svelte';
  import { estadoCaixa } from './estadoCaixa';
  import FaixaAtual from './FaixaAtual.svelte';
  import FolhaQualidade from './FolhaQualidade.svelte';
  import Progresso from './Progresso.svelte';
  import SeloQualidade from './SeloQualidade.svelte';
  import Volume from './Volume.svelte';

  interface Propriedades {
    variante?: VarianteTocador;
  }

  let { variante = 'compacta' }: Propriedades = $props();

  const tocador = getTocador();
  let folhaQualidadeAberta = $state(false);
  const vazio = $derived(tocador.faixaId === '');
  const estado = $derived(estadoCaixa(tocador.faixaId));
  const tierSelo = $derived(tierConhecido(tocador.qualidadeTier));
  const completa = $derived(variante === 'completa');
</script>

<div
  class="tocador"
  data-variante={variante}
  data-estado={estado}
  data-tier={tierSelo ?? undefined}
  data-efeito={efeitos.ligado ? plataforma.sistema : 'outro'}
  aria-busy={tocador.buffering}
  {@attach () => {
    const parar = plataforma.emTauri ? tocador.assinarEventos() : null;
    if (plataforma.emTauri) void tocador.atualizar();
    let quadro = 0;
    const bater = () => {
      tocador.baterRelogio();
      quadro = requestAnimationFrame(bater);
    };
    quadro = requestAnimationFrame(bater);
    return () => {
      cancelAnimationFrame(quadro);
      parar?.();
    };
  }}
>
  <div class="barra">
    <div class="centro">
      <Controles
        tocando={tocador.tocando}
        podeTransportar={!vazio}
        embaralhado={tocador.embaralhado}
        repeticao={tocador.repeat}
        aoAlternar={() => void tocador.alternarReproducao()}
        aoAnterior={() => void tocador.anterior()}
        aoProxima={() => void tocador.proxima()}
        aoEmbaralhar={() => void tocador.alternarEmbaralhamento()}
        aoRepetir={() => void tocador.alternarRepeticao()}
      />
      {#if !completa}
        <Progresso
          exibicaoMs={tocador.exibicaoMs}
          duracaoMs={tocador.duracaoMs}
          fracao={tocador.fracao}
          desabilitado={vazio}
          tier={tierSelo}
          aoPedir={(fracao) => tocador.pedirSeekVisual(fracao)}
          aoConfirmar={(fracao) => tocador.confirmarSeek(fracao)}
          aoCancelar={() => tocador.cancelarSeek()}
        />
      {/if}
    </div>
    <div class="zona">
      <FaixaAtual trackId={tocador.faixaId} foto={tocador.foto} origem={tocador.origem} />
      <div class="acoes-faixa">
        <BotaoIcone
          rotulo="Favoritar"
          nome="favorito"
          foco="tocador-favorito"
          desabilitado
          motivo="Favoritar chega com o contrato novo"
          aoAcionar={() => {}}
        />
        <BotaoIcone
          rotulo="Mais ações"
          nome="reticencias"
          foco="tocador-acoes"
          desabilitado
          motivo="Menu de ações ainda não existe"
          aoAcionar={() => {}}
        />
      </div>
    </div>
    <div class="lateral">
      <div class="lateral-item lateral-item-letra">
        <BotaoIcone
          rotulo="Letra"
          nome="letra"
          foco="tocador-letra"
          desabilitado
          motivo="Sem comando de letra no shell; lyrics do core ainda vem cru"
          aoAcionar={() => {}}
        />
      </div>
      <div class="lateral-item lateral-item-fila">
        <BotaoIcone
          rotulo="Fila"
          nome="fila"
          foco="tocador-fila"
          pressionado={filaPainel.aberta}
          expandido={filaPainel.aberta}
          aoAcionar={() => filaPainel.alternar()}
        />
      </div>
      <div class="lateral-item lateral-item-dispositivo">
        <BotaoIcone
          rotulo="Dispositivo"
          nome="dispositivo"
          foco="tocador-dispositivo"
          desabilitado
          motivo="Seletor de dispositivo depende da UI; devices.list já está no IPC"
          aoAcionar={() => {}}
        />
      </div>
      <div class="lateral-item lateral-item-volume">
        <Volume
          nivel={tocador.volume}
          travado={tocador.volumeTravado}
          motivoTrava={tocador.volumeLockReason}
          conhecido={tocador.volumeConhecido}
          mudo={tocador.mudo}
          erro={tocador.erroVolume}
          aoDefinir={(nivel) => void tocador.definirVolume(nivel)}
          aoAlternarMudo={() => void tocador.alternarMudo()}
        />
      </div>
      <div class="ancora-qualidade">
        <SeloQualidade
          rotulo={tocador.qualidadeRotulo}
          tier={tierSelo}
          aberto={folhaQualidadeAberta}
          aoAbrir={() => {
            folhaQualidadeAberta = !folhaQualidadeAberta;
          }}
        />
        <FolhaQualidade
          aberta={folhaQualidadeAberta}
          qualidadeAtual={tocador.qualidadePedida}
          rotuloAtual={tocador.qualidadeRotulo}
          erro={tocador.erroQualidade}
          aoEscolher={(qualidade: PlaybackQuality) => tocador.definirQualidade(qualidade)}
          aoFechar={() => {
            folhaQualidadeAberta = false;
          }}
        />
      </div>
    </div>
    {#if tocador.erro}
      <p class="erro" role="alert">{tocador.erro}</p>
    {/if}
  </div>
  {#if completa}
    <div class="borda-progresso">
      <Progresso
        exibicaoMs={tocador.exibicaoMs}
        duracaoMs={tocador.duracaoMs}
        fracao={tocador.fracao}
        desabilitado={vazio}
        tier={tierSelo}
        embutido
        aoPedir={(fracao) => tocador.pedirSeekVisual(fracao)}
        aoConfirmar={(fracao) => tocador.confirmarSeek(fracao)}
        aoCancelar={() => tocador.cancelarSeek()}
      />
    </div>
  {/if}
</div>

<style>
  .tocador {
    container: tocador / inline-size;
    display: block grid;
    align-items: center;
    min-block-size: var(--tl-size-player-bar);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-lg);
    border-block-start: var(--tl-size-hairline) solid var(--tl-color-border);
  }

  .barra {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.6fr) minmax(0, 1fr);
    grid-template-areas:
      'zona centro lateral'
      'erro erro erro';
    align-items: center;
    gap: max(var(--tl-space-xs), 2cqi);
    min-inline-size: 0;
  }

  .ancora-qualidade {
    position: relative;
    flex: none;
    margin-inline-start: var(--tl-space-sm);
  }

  .tocador[data-tier='lossy'] {
    --trilho-cor: var(--tl-color-quality-low);
  }

  .tocador[data-tier='lossless'] {
    --trilho-cor: var(--tl-color-quality-lossless);
  }

  .tocador[data-tier='hi_res'] {
    --trilho-cor: var(--tl-color-quality-hi-res);
  }

  .tocador[data-tier='hi_res_192'] {
    --trilho-cor: color-mix(in oklab, var(--tl-color-quality-hi-res) 58%, var(--tl-color-danger));
  }

  .tocador[data-variante='completa'] {
    container: tocador-pill / inline-size;
    background: color-mix(in oklab, var(--tl-color-surface) 88%, var(--tl-color-background));
    position: relative;
    inline-size: 100%;
    max-inline-size: var(--tl-size-content-max);
    min-block-size: var(--tl-size-player-bar);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: calc(var(--tl-radius-xl) + var(--tl-radius-lg));
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-page);
    box-shadow: var(--tl-elevation-3);
    pointer-events: auto;
  }

  .tocador[data-variante='completa'] .barra {
    grid-template-columns: auto minmax(0, 1fr) auto;
    grid-template-areas:
      'centro zona lateral'
      'erro erro erro';
  }

  @media (prefers-reduced-motion: no-preference) {
    .tocador[data-variante='completa'] {
      transition:
        max-inline-size var(--tl-motion-base) var(--tl-motion-easing-standard),
        min-block-size var(--tl-motion-base) var(--tl-motion-easing-standard);
    }
  }

  .tocador[data-variante='completa'][data-estado='idle'] {
    max-inline-size: calc(var(--tl-size-mobile-min-width) - var(--tl-space-sm));
    min-block-size: var(--tl-size-mini-player);
  }

  .tocador[data-variante='completa'][data-estado='idle'] .barra {
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas:
      'zona'
      'centro'
      'erro';
  }

  .tocador[data-variante='completa'][data-estado='idle']:not(:has(.erro)) .centro,
  .tocador[data-variante='completa'][data-estado='idle'] .lateral,
  .tocador[data-variante='completa'][data-estado='idle'] .borda-progresso {
    display: none;
  }

  .zona {
    grid-area: zona;
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .acoes-faixa {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .lateral {
    grid-area: lateral;
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .lateral-item {
    display: block flow;
    flex: none;
  }

  .centro {
    grid-area: centro;
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .borda-progresso {
    position: absolute;
    inset-block-end: var(--tl-space-xxs);
    inset-inline: var(--tl-space-page);
    display: var(--progresso-exibivel, block);
    pointer-events: auto;
  }

  .erro {
    grid-area: erro;
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-align: center;
    text-wrap: pretty;
  }

  /* erro estoura o piso de altura da pill: a linha de progresso sai da conta
     via custom property, direção pai→filho do talune-css */
  .tocador[data-variante='completa']:has(.erro) {
    --progresso-exibivel: none;
  }

  @container tocador-pill (inline-size < 56rem) { /* token-pendente: limiar da pill média, pedir token ao talune-design */
    .acoes-faixa,
    .lateral-item-letra,
    .lateral-item-dispositivo {
      display: none;
    }
  }

  @container tocador-pill (inline-size < 45rem) { /* token-pendente: limiar da mini-pill, pedir token ao talune-design */
    .tocador[data-variante='completa'] .barra {
      grid-template-columns: minmax(0, 1fr) auto auto;
      grid-template-areas:
        'zona centro lateral'
        'erro erro erro';
    }

    .lateral-item-fila,
    .lateral-item-volume {
      display: none;
    }
  }
</style>
