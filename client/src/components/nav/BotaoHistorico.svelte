<script lang="ts">
  import SetaNavegacao from '../comum/SetaNavegacao.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  let historico = $state<string[]>([]);
  let indiceAtual = $state(0);
  let inicializado = false;

  $effect(() => {
    const rota = typeof location !== 'undefined' ? location.hash || '#/' : '';

    if (!inicializado) {
      historico = [rota];
      indiceAtual = 0;
      inicializado = true;
    }

    const aoTrocarHash = () => {
      const novaRota = location.hash || '#/';
      if (novaRota === historico[indiceAtual]) return;

      if (indiceAtual + 1 < historico.length && historico[indiceAtual + 1] === novaRota) {
        indiceAtual += 1;
      } else if (indiceAtual - 1 >= 0 && historico[indiceAtual - 1] === novaRota) {
        indiceAtual -= 1;
      } else {
        historico = [...historico.slice(0, indiceAtual + 1), novaRota];
        indiceAtual = historico.length - 1;
      }
    };

    window.addEventListener('hashchange', aoTrocarHash);
    return () => window.removeEventListener('hashchange', aoTrocarHash);
  });

  const podeVoltar = $derived(indiceAtual > 0);
  const podeAvancar = $derived(indiceAtual < historico.length - 1);
  const dicio = $derived(dicionarioAtivo());
  const rotuloVoltar = $derived(t(dicio, 'nav.voltar'));
  const rotuloAvancar = $derived(t(dicio, 'nav.avancar'));

  function voltar(): void {
    if (!podeVoltar) return;
    const destino = historico[indiceAtual - 1];
    if (destino !== undefined) {
      indiceAtual -= 1;
      location.hash = destino;
    }
  }

  function avancar(): void {
    if (!podeAvancar) return;
    const destino = historico[indiceAtual + 1];
    if (destino !== undefined) {
      indiceAtual += 1;
      location.hash = destino;
    }
  }
</script>

<div class="historico">
  <SetaNavegacao sentido="voltar" rotulo={rotuloVoltar} desabilitado={!podeVoltar} aoClicar={voltar} />
  <SetaNavegacao sentido="avancar" rotulo={rotuloAvancar} desabilitado={!podeAvancar} aoClicar={avancar} />
</div>

<style>
  .historico {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-none);
  }
</style>
