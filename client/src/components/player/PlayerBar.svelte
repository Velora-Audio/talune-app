<script lang="ts">
  import type { VarianteTocador } from '../../lib/ipc/modoTocador.svelte';
  import type { PlaybackQuality } from '../../lib/ipc/types';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { filaPainel } from '../../lib/fila/filaPainelInstancia';
  import { plataforma } from '../../lib/janela/plataforma.svelte';
  import { efeitos } from '../../lib/janela/efeitos.svelte';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import { tierConhecido } from '../../lib/tocador/qualidades';
  import BotaoIcone from './BotaoIcone.svelte';
  import BotaoSalvarFaixa from './BotaoSalvarFaixa.svelte';
  import MenuContexto, { type EntradaMenu } from '../comum/MenuContexto.svelte';
  import DeviceList from '../configuracoes/DeviceList.svelte';
  import { textoFallbackSaida } from '../../lib/configuracoes/saida';
  import { saidaAudio } from '../../lib/configuracoes/saida.svelte';
  import { tocandoAgora } from '../../lib/tocador/tocandoAgora.svelte';
  import { artistasDaFaixa, destinoDoAlbum } from '../../lib/tocador/linksDaFaixa';
  import Controles from './Controles.svelte';
  import { estadoCaixa } from './estadoCaixa';
  import FaixaAtual from './FaixaAtual.svelte';
  import FolhaQualidade from './FolhaQualidade.svelte';
  import Progresso from './Progresso.svelte';
  import SeloQualidade from './SeloQualidade.svelte';
  import Volume from './Volume.svelte';

  interface Propriedades {
    variante?: VarianteTocador;
    sobre?: boolean;
  }

  let { variante = 'compacta', sobre = false }: Propriedades = $props();

  const tocador = getTocador();
  let folhaQualidadeAberta = $state(false);
  let dispositivoAberto = $state(false);
  let menuAberto = $state(false);
  let menuPosicao = $state({ x: 0, y: 0 });
  const dicio = $derived(dicionarioAtivo());
  const vazio = $derived(tocador.faixaId === '');
  const motivoVazio = $derived(vazio ? t(dicio, 'player.nada-tocando') : undefined);
  const tituloFaixaAtual = $derived(
    tocador.foto?.titulo ?? t(dicio, 'player.titulo-indisponivel'),
  );
  const itensMenuAcoes = $derived.by((): EntradaMenu[] => {
    const itens: EntradaMenu[] = [];
    if (destinoDoAlbum(tocador.foto) !== null) {
      itens.push({ tipo: 'item', id: 'ir-album', rotulo: t(dicio, 'player.menu.ir-album'), icone: 'album' });
    }
    for (const artista of artistasDaFaixa(tocador.foto)) {
      itens.push({
        tipo: 'item',
        id: `ir-artista:${artista.destino}`,
        rotulo: artista.nome,
        icone: 'artista',
      });
    }
    if (itens.length > 0) return itens;
    return [
      {
        tipo: 'item',
        id: 'sem-destino',
        rotulo: t(dicio, 'player.menu.sem-album'),
        desabilitado: true,
        motivo: t(dicio, 'player.menu.sem-album'),
      },
    ];
  });
  const estado = $derived(estadoCaixa(tocador.faixaId));
  const tierSelo = $derived(tierConhecido(tocador.qualidadeTier));
  const seloCarregando = $derived(
    !vazio && tocador.qualidadeRotulo === null && tocador.foto?.idFaixa !== tocador.faixaId,
  );

  function alternarDispositivos(): void {
    if (dispositivoAberto) {
      dispositivoAberto = false;
      return;
    }
    dispositivoAberto = true;
    menuAberto = false;
    void saidaAudio.carregarDispositivos();
    void saidaAudio.lerEstado();
  }

  function posicaoDoBotao(chave: string): { x: number; y: number } {
    if (typeof document === 'undefined') return { x: 0, y: 0 };
    const no = document.querySelector(`[data-focus-key="${chave}"]`);
    const caixa = no instanceof HTMLElement ? no.getBoundingClientRect() : null;
    if (caixa === null) return { x: 0, y: 0 };
    return { x: caixa.left, y: caixa.bottom };
  }

  function abrirMenuAcoes(): void {
    if (menuAberto) {
      menuAberto = false;
      return;
    }
    menuPosicao = posicaoDoBotao('tocador-acoes');
    menuAberto = true;
    dispositivoAberto = false;
  }

  function acionarMenuAcoes(id: string): void {
    menuAberto = false;
    if (id === 'ir-album') {
      const destino = destinoDoAlbum(tocador.foto);
      if (destino !== null) location.hash = destino;
      return;
    }
    if (id.startsWith('ir-artista:')) {
      location.hash = id.slice('ir-artista:'.length);
    }
  }

  function aoTeclarPainel(evento: KeyboardEvent): void {
    if (evento.key === 'Escape') dispositivoAberto = false;
  }
</script>

<div
  class="tocador"
  data-variante={variante}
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
  <div class="zona">
    <FaixaAtual trackId={tocador.faixaId} foto={tocador.foto} origem={tocador.origem} />
    <div class="acoes-faixa">
      <BotaoSalvarFaixa />
      <BotaoIcone
        rotulo={t(dicio, 'comum.mais-acoes-para', { titulo: tituloFaixaAtual })}
        nome="reticencias"
        foco="tocador-acoes"
        desabilitado={vazio}
        motivo={motivoVazio}
        pressionado={menuAberto}
        aoAcionar={() => abrirMenuAcoes()}
      />
    </div>
  </div>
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
    {#if tocador.erro}
      <p class="erro" role="alert">{tocador.erro}</p>
    {/if}
  </div>
  <div class="lateral">
    <BotaoIcone
      rotulo={t(dicio, 'player.tocando-agora.abrir')}
      nome="letra"
      foco="tocador-letra"
      desabilitado={vazio}
      motivo={motivoVazio}
      aoAcionar={() => tocandoAgora.abrir()}
    />
    <BotaoIcone
      rotulo={t(dicio, 'ajustes.audio.dispositivo')}
      nome="dispositivo"
      foco="tocador-dispositivo"
      desabilitado={vazio}
      motivo={motivoVazio}
      pressionado={dispositivoAberto}
      aoAcionar={() => alternarDispositivos()}
    />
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
    <div class="ancora-qualidade">
      <SeloQualidade
        rotulo={tocador.qualidadeRotulo}
        tier={tierSelo}
        carregando={seloCarregando}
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
      aoAcionar={() => filaPainel.alternar()}
    />
  </div>
</div>

{#if dispositivoAberto}
  <div
    class="painel-flutuante"
    role="dialog"
    tabindex={-1}
    aria-label={t(dicio, 'ajustes.audio.saida.titulo')}
    onkeydown={aoTeclarPainel}
  >
    <DeviceList
      rotulo={t(dicio, 'ajustes.audio.dispositivo')}
      dispositivos={saidaAudio.dispositivos}
      selecionado={saidaAudio.selecionado}
      carregando={saidaAudio.carregando}
      erro={saidaAudio.erro}
      fallback={textoFallbackSaida(saidaAudio.fallback)}
      aoSelecionar={(id) => void saidaAudio.selecionar(id)}
      aoRecarregar={() => void saidaAudio.carregarDispositivos()}
    />
    <div class="painel-acoes">
      <BotaoIcone
        rotulo={t(dicio, 'player.dispositivo.fechar')}
        nome="fechar"
        foco="tocador-dispositivo-fechar"
        aoAcionar={() => {
          dispositivoAberto = false;
        }}
      />
    </div>
  </div>
{/if}

{#if menuAberto}
  <MenuContexto
    rotulo={t(dicio, 'comum.mais-acoes-para', { titulo: tituloFaixaAtual })}
    titulo={tituloFaixaAtual}
    subtitulo={tocador.foto?.artista}
    itens={itensMenuAcoes}
    x={menuPosicao.x}
    y={menuPosicao.y}
    aoAcionar={acionarMenuAcoes}
    aoFechar={() => {
      menuAberto = false;
    }}
  />
{/if}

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
    --trilho-cor: var(--tl-accent-efetivo);
  }

  .tocador[data-tier='hi_res'] {
    --trilho-cor: var(--tl-color-quality-hi-res);
  }

  .tocador[data-tier='hi_res_192'] {
    --trilho-cor: color-mix(in oklab, var(--tl-color-quality-hi-res) 58%, var(--tl-color-danger));
  }

  .tocador[data-variante='completa'] {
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

  .tocador[data-sobre] {
    background: none;
    border: none;
    box-shadow: none;
  }

  @media (prefers-reduced-motion: no-preference) {
    .tocador[data-variante='completa'] {
      transition:
        max-inline-size var(--tl-motion-base) var(--tl-motion-easing-standard),
        min-block-size var(--tl-motion-base) var(--tl-motion-easing-standard);
    }
  }

  .tocador[data-variante='completa'][data-estado='idle'] {
    grid-template-columns: minmax(0, 1fr);
    max-inline-size: calc(var(--tl-size-mobile-min-width) - var(--tl-space-sm));
    min-block-size: var(--tl-size-mini-player);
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

  .acoes-faixa {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
  }

  .lateral {
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-sm);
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

  .painel-flutuante {
    position: fixed;
    inset-inline-end: var(--tl-space-lg);
    inset-block-end: calc(var(--tl-size-player-bar) + var(--tl-space-sm));
    z-index: var(--tl-z-dialog);
    display: block grid;
    gap: var(--tl-space-sm);
    inline-size: min(calc(var(--tl-size-content-max) / 2), calc(100dvi - var(--tl-space-xl)));
    padding: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface-overlay);
    box-shadow: var(--tl-elevation-3);
  }

  .painel-acoes {
    display: block flex;
    justify-content: end;
  }

  /* erro estoura o piso de altura da pill: a linha de progresso sai da conta
     via custom property, direção pai→filho do talune-css */
  .tocador[data-variante='completa']:has(.erro) {
    --progresso-exibivel: none;
  }
</style>
