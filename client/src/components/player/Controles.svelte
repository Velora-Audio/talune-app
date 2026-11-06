<script lang="ts">
  import BotaoIcone from './BotaoIcone.svelte';

  interface Propriedades {
    tocando: boolean;
    podeTransportar: boolean;
    embaralhado: boolean;
    aoAlternar: () => void;
    aoAnterior: () => void;
    aoProxima: () => void;
    aoEmbaralhar: () => void;
  }

  let {
    tocando,
    podeTransportar,
    embaralhado,
    aoAlternar,
    aoAnterior,
    aoProxima,
    aoEmbaralhar,
  }: Propriedades = $props();
</script>

<div class="transporte">
  <BotaoIcone
    rotulo="Embaralhar"
    nome="embaralhar"
    foco="tocador-embaralhar"
    pressionado={embaralhado}
    desabilitado={!podeTransportar}
    motivo="Nada tocando"
    aoAcionar={aoEmbaralhar}
  />
  <BotaoIcone
    rotulo="Anterior"
    nome="anterior"
    foco="tocador-anterior"
    desabilitado={!podeTransportar}
    motivo="Nada tocando"
    aoAcionar={aoAnterior}
  />
  <BotaoIcone
    rotulo={tocando ? 'Pausar' : 'Tocar'}
    nome={tocando ? 'pausar' : 'tocar'}
    foco="tocador-tocar"
    destaque
    desabilitado={!podeTransportar}
    motivo="Nada tocando"
    aoAcionar={aoAlternar}
  />
  <BotaoIcone
    rotulo="Próxima"
    nome="proxima"
    foco="tocador-proxima"
    desabilitado={!podeTransportar}
    motivo="Nada tocando"
    aoAcionar={aoProxima}
  />
  <BotaoIcone
    rotulo="Repetir"
    nome="repetir"
    foco="tocador-repetir"
    desabilitado
    motivo="Repetir chega com o contrato novo"
    aoAcionar={() => {}}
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
