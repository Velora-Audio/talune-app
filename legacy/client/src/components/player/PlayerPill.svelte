<script lang="ts">
  import type { PlaybackQuality } from '../../lib/ipc/types';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { filaPainel } from '../../lib/fila/filaPainelInstancia';
  import { plataforma } from '../../lib/janela/plataforma.svelte';
  import { efeitos } from '../../lib/janela/efeitos.svelte';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import { tierConhecido } from '../../lib/tocador/qualidades';
  import { rotuloRepeticao } from '../../lib/tocador/repeticao';
  import BotaoIcone from './BotaoIcone.svelte';
  import BotaoSalvarFaixa from './BotaoSalvarFaixa.svelte';
  import { estadoCaixa } from './estadoCaixa';
  import FaixaAtual from './FaixaAtual.svelte';
  import FolhaQualidade from './FolhaQualidade.svelte';
  import Progresso from './Progresso.svelte';
  import SeloQualidade from './SeloQualidade.svelte';
  import Volume from './Volume.svelte';

  const tocador = getTocador();
  interface Propriedades {
    sobre?: boolean;
  }

  let { sobre = false }: Propriedades = $props();
  let folhaQualidadeAberta = $state(false);
  const dicio = $derived(dicionarioAtivo());
  const vazio = $derived(tocador.faixaId === '');
  const nadaTocando = $derived(t(dicio, 'player.nada-tocando'));
  const estado = $derived(estadoCaixa(tocador.faixaId));
  const tierSelo = $derived(tierConhecido(tocador.qualidadeTier));
  const seloCarregando = $derived(
    !vazio && tocador.qualidadeRotulo === null && tocador.foto?.idFaixa !== tocador.faixaId,
  );
  const iconeRepetir = $derived(tocador.repeat === 'One' ? 'repetir-1' : 'repetir');
  const ativoRepetir = $derived(tocador.repeat !== null && tocador.repeat !== 'Off');
</script>

<div
  class="pill"
  data-variante="completa"
  data-sobre={sobre ? '' : undefined}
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
  <div class="transporte" role="group" aria-label={t(dicio, 'player.transporte')}>
    <div class="opcional">
      <BotaoIcone
        rotulo={t(dicio, 'player.embaralhar')}
        nome="embaralhar"
        foco="tocador-embaralhar"
        pressionado={tocador.embaralhado}
        desabilitado={vazio}
        motivo={nadaTocando}
        aoAcionar={() => void tocador.alternarEmbaralhamento()}
      />
    </div>
    <BotaoIcone
      rotulo={t(dicio, 'player.anterior')}
      nome="anterior"
      foco="tocador-anterior"
      desabilitado={vazio}
      motivo={nadaTocando}
      aoAcionar={() => void tocador.anterior()}
    />
    <BotaoIcone
      rotulo={tocador.tocando ? t(dicio, 'player.pausar') : t(dicio, 'player.tocar')}
      nome={tocador.tocando ? 'pausar' : 'tocar'}
      foco="tocador-tocar"
      destaque
      desabilitado={vazio}
      motivo={nadaTocando}
      aoAcionar={() => void tocador.alternarReproducao()}
    />
    <BotaoIcone
      rotulo={t(dicio, 'player.proxima')}
      nome="proxima"
      foco="tocador-proxima"
      desabilitado={vazio}
      motivo={nadaTocando}
      aoAcionar={() => void tocador.proxima()}
    />
    <div class="opcional">
      <BotaoIcone
        rotulo={rotuloRepeticao(tocador.repeat, dicio)}
        nome={iconeRepetir}
        foco="tocador-repetir"
        pressionado={ativoRepetir}
        desabilitado={vazio}
        motivo={nadaTocando}
        aoAcionar={() => void tocador.alternarRepeticao()}
      />
    </div>
  </div>
  <div class="lcd">
    <FaixaAtual trackId={tocador.faixaId} foto={tocador.foto} origem={tocador.origem} lcd />
    <div class="progresso">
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
  </div>
  <div class="direita">
    <BotaoSalvarFaixa />
    <div class="volume-slot">
      <Volume
        nivel={tocador.volume}
        travado={tocador.volumeTravado}
        motivoTrava={tocador.volumeLockReason}
        conhecido={tocador.volumeConhecido}
        mudo={tocador.mudo}
        erro={tocador.erroVolume}
        aoDefinir={(nivel) => void tocador.definirVolume(nivel)}
        aoSoltar={() => tocador.confirmarVolume()}
        aoAlternarMudo={() => void tocador.alternarMudo()}
      />
    </div>
    <div class="ancora-qualidade">
      <SeloQualidade
        rotulo={tocador.qualidadeRotulo}
        carregando={seloCarregando}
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
    <BotaoIcone
      rotulo={t(dicio, 'player.fila')}
      nome="fila"
      foco="tocador-fila"
      pressionado={filaPainel.aberta}
      expandido={filaPainel.aberta}
      aoAcionar={() => filaPainel.alternar()}
    />
  </div>
  {#if tocador.erro}
    <p class="erro" role="alert">{tocador.erro}</p>
  {/if}
</div>

<style>
  .pill {
    container: pill / inline-size;
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    grid-template-areas:
      'transporte lcd direita'
      'erro erro erro';
    align-items: center;
    column-gap: var(--tl-space-lg);
    inline-size: 100%;
    max-inline-size: calc(var(--tl-size-rail) * 4); /* token-pendente: largura máxima da pill, pedir token ao talune-design */
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-xl);
    background: color-mix(in oklab, var(--tl-color-surface) 88%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-3);
    pointer-events: auto;
  }

  .pill[data-sobre] {
    background: none;
    border: none;
    box-shadow: none;
  }

  .pill[data-sobre] .lcd {
    background: none;
  }

  .pill[data-tier='lossy'] {
    --trilho-cor: var(--tl-color-quality-low);
  }

  .pill[data-tier='lossless'] {
    --trilho-cor: var(--tl-accent-efetivo);
  }

  .pill[data-tier='hi_res'] {
    --trilho-cor: var(--tl-color-quality-hi-res);
  }

  .pill[data-tier='hi_res_192'] {
    --trilho-cor: color-mix(in oklab, var(--tl-color-quality-hi-res) 58%, var(--tl-color-danger));
  }

  .transporte {
    grid-area: transporte;
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .opcional {
    display: block grid;
    place-items: center;
    flex: none;
  }

  .lcd {
    grid-area: lcd;
    position: relative;
    min-inline-size: 0;
    padding-block: var(--tl-space-xs) var(--tl-space-sm);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    background: var(--tl-color-surface-raised);
  }

  .progresso {
    position: absolute;
    inset-block-end: var(--tl-space-xxs);
    inset-inline: var(--tl-space-sm);
  }

  .direita {
    grid-area: direita;
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-xs);
  }

  .volume-slot {
    position: relative;
    flex: none;
    inline-size: var(--tl-size-player-action);
  }

  .ancora-qualidade {
    position: relative;
    flex: none;
    margin-inline-start: var(--tl-space-xs);
  }

  .erro {
    grid-area: erro;
    padding-block-start: var(--tl-space-xs);
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-align: center;
    text-wrap: pretty;
  }

  .pill[data-estado='idle']:not(:has(.erro)) .transporte,
  .pill[data-estado='idle'] .direita {
    display: none;
  }

  .pill[data-estado='idle'] {
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas:
      'lcd'
      'erro';
    max-inline-size: calc(var(--tl-size-mobile-min-width) - var(--tl-space-sm));
  }

  .pill:has(.erro) .progresso {
    display: none;
  }

  @media (prefers-reduced-motion: no-preference) {
    .pill {
      transition: max-inline-size var(--tl-motion-base) var(--tl-motion-easing-standard);
    }
  }

  @container pill (inline-size < 44rem) { /* token-pendente: limiar da pill estreita, pedir token ao talune-design */
    .opcional {
      display: none;
    }
  }
</style>
