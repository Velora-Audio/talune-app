<script lang="ts">
  import Botao from '../components/comum/Botao.svelte';
  import { getTocador } from '../lib/tocador/Tocador.svelte';

  const tocador = getTocador();
</script>

<section class="rota" aria-labelledby="library-title">
  <div class="cabecalho">
    <h1 id="library-title" data-focus-key="route-library" tabindex="-1">Biblioteca</h1>
    <Botao
      variante="primario"
      desabilitado={tocador.ocupadoBiblioteca}
      aoClicar={() => void tocador.tocarBibliotecaEmbaralhada()}
    >
      {tocador.ocupadoBiblioteca ? 'Buscando…' : 'Embaralhar e tocar'}
    </Botao>
  </div>
  {#if tocador.erro}
    <p class="erro" role="alert">{tocador.erro}</p>
  {/if}
  <p class="nota-rota">Rota do shell. A biblioteca ainda não foi implementada.</p>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
  }

  .cabecalho {
    display: block flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  .nota-rota {
    color: var(--tl-color-text-secondary);
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }
</style>
