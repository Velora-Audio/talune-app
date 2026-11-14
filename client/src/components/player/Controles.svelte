<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { rotuloRepeticao } from '../../lib/tocador/repeticao';
  import BotaoIcone from './BotaoIcone.svelte';

  interface Propriedades {
    tocando: boolean;
    podeTransportar: boolean;
    embaralhado: boolean;
    repeticao: string | null;
    aoAlternar: () => void;
    aoAnterior: () => void;
    aoProxima: () => void;
    aoEmbaralhar: () => void;
    aoRepetir: () => void;
  }

  let {
    tocando,
    podeTransportar,
    embaralhado,
    repeticao,
    aoAlternar,
    aoAnterior,
    aoProxima,
    aoEmbaralhar,
    aoRepetir,
  }: Propriedades = $props();

  const iconeRepetir = $derived(repeticao === 'One' ? 'repetir-1' : 'repetir');
  const ativoRepetir = $derived(repeticao !== null && repeticao !== 'Off');
  const dicio = $derived(dicionarioAtivo());
  const nadaTocando = $derived(t(dicio, 'player.nada-tocando'));
</script>

<div class="transporte">
  <BotaoIcone
    rotulo={t(dicio, 'player.embaralhar')}
    nome="embaralhar"
    foco="tocador-embaralhar"
    pressionado={embaralhado}
    desabilitado={!podeTransportar}
    motivo={nadaTocando}
    aoAcionar={aoEmbaralhar}
  />
  <BotaoIcone
    rotulo={t(dicio, 'player.anterior')}
    nome="anterior"
    foco="tocador-anterior"
    desabilitado={!podeTransportar}
    motivo={nadaTocando}
    aoAcionar={aoAnterior}
  />
  <BotaoIcone
    rotulo={tocando ? t(dicio, 'player.pausar') : t(dicio, 'player.tocar')}
    nome={tocando ? 'pausar' : 'tocar'}
    foco="tocador-tocar"
    destaque
    desabilitado={!podeTransportar}
    motivo={nadaTocando}
    aoAcionar={aoAlternar}
  />
  <BotaoIcone
    rotulo={t(dicio, 'player.proxima')}
    nome="proxima"
    foco="tocador-proxima"
    desabilitado={!podeTransportar}
    motivo={nadaTocando}
    aoAcionar={aoProxima}
  />
  <BotaoIcone
    rotulo={rotuloRepeticao(repeticao, dicio)}
    nome={iconeRepetir}
    foco="tocador-repetir"
    pressionado={ativoRepetir}
    desabilitado={!podeTransportar}
    motivo={nadaTocando}
    aoAcionar={aoRepetir}
  />
</div>

<style>
  .transporte {
    display: block flex;
    align-items: center;
    justify-content: center;
    gap: var(--tl-space-sm);
  }
</style>
