<script lang="ts">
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
</script>

<div class="transporte">
  <div class="controle controle-opcional">
    <BotaoIcone
      rotulo="Embaralhar"
      nome="embaralhar"
      foco="tocador-embaralhar"
      pressionado={embaralhado}
      desabilitado={!podeTransportar}
      motivo="Nada tocando"
      aoAcionar={aoEmbaralhar}
    />
  </div>
  <div class="controle controle-opcional">
    <BotaoIcone
      rotulo="Anterior"
      nome="anterior"
      foco="tocador-anterior"
      desabilitado={!podeTransportar}
      motivo="Nada tocando"
      aoAcionar={aoAnterior}
    />
  </div>
  <div class="controle">
    <BotaoIcone
      rotulo={tocando ? 'Pausar' : 'Tocar'}
      nome={tocando ? 'pausar' : 'tocar'}
      foco="tocador-tocar"
      destaque
      desabilitado={!podeTransportar}
      motivo="Nada tocando"
      aoAcionar={aoAlternar}
    />
  </div>
  <div class="controle">
    <BotaoIcone
      rotulo="Próxima"
      nome="proxima"
      foco="tocador-proxima"
      desabilitado={!podeTransportar}
      motivo="Nada tocando"
      aoAcionar={aoProxima}
    />
  </div>
  <div class="controle controle-opcional">
    <BotaoIcone
      rotulo={rotuloRepeticao(repeticao)}
      nome={iconeRepetir}
      foco="tocador-repetir"
      pressionado={ativoRepetir}
      desabilitado={!podeTransportar}
      motivo="Nada tocando"
      aoAcionar={aoRepetir}
    />
  </div>
</div>

<style>
  .transporte {
    display: block flex;
    align-items: center;
    justify-content: center;
    gap: var(--tl-space-sm);
  }

  .controle {
    display: block grid;
    place-items: center;
    flex: none;
  }

  @container tocador-pill (inline-size < 45rem) { /* token-pendente: limiar da mini-pill, pedir token ao talune-design */
    .controle-opcional {
      display: none;
    }
  }
</style>
