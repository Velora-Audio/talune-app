<script lang="ts">
  import {
    dicaVolume,
    nivelPorRoda,
    nivelPorTecla,
    tipoIconeVolume,
  } from '../../lib/tocador/maquinaVolume';
  import Icone, { type NomeGlifo } from '../Icone.svelte';
  import Trilho from './Trilho.svelte';

  interface Propriedades {
    nivel: number;
    travado: boolean;
    conhecido: boolean;
    erro: string | null;
    aoDefinir: (nivel: number) => void;
  }

  let { nivel, travado, conhecido, erro, aoDefinir }: Propriedades = $props();

  const bloqueado = $derived(travado || !conhecido);
  const dica = $derived(conhecido ? dicaVolume(nivel, travado) : 'Volume ainda não chegou do engine');
  const nome = $derived(nomeDoIcone(tipoIconeVolume(nivel, travado)));

  function nomeDoIcone(tipo: ReturnType<typeof tipoIconeVolume>): NomeGlifo {
    if (tipo === 'mudo') return 'volume-mudo';
    if (tipo === 'baixo') return 'volume-baixo';
    if (tipo === 'travado') return 'volume-travado';
    return 'volume-alto';
  }
</script>

<div class="volume">
  <span class="glifo" aria-hidden="true">
    <Icone {nome} />
  </span>
  <Trilho
    fracao={nivel}
    rotulo="Volume"
    valorTexto={dica}
    valorAgora={Math.round(nivel * 100)}
    valorMaximo={100}
    foco="tocador-volume"
    desabilitado={bloqueado}
    descricao={erro ? 'volume-erro' : null}
    titulo={dica}
    aoTecla={(tecla, fracao) => nivelPorTecla(fracao, tecla, bloqueado)}
    aoRoda={(deltaY, fracao) => nivelPorRoda(fracao, deltaY, bloqueado)}
    aoArrastar={aoDefinir}
  />
  {#if erro}
    <p id="volume-erro" class="erro" role="alert">{erro}</p>
  {/if}
</div>

<style>
  .volume {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .glifo {
    display: block flex;
    color: var(--tl-color-text-secondary);
  }

  .erro {
    grid-column: 1 / -1;
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }
</style>
