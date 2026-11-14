<script lang="ts">
  import Botao from '../comum/Botao.svelte';
  import Dialogo from '../comum/Dialogo.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  interface Propriedades {
    rotulo: string;
    titulo: string;
    descricao?: string | null;
    consequenciaTitulo?: string | null;
    consequenciaTexto?: string | null;
    textoConfirmar?: string;
    textoCancelar?: string;
    desabilitado?: boolean;
    aoConfirmar: () => void | Promise<void>;
  }

  let {
    rotulo,
    titulo,
    descricao = null,
    consequenciaTitulo = null,
    consequenciaTexto = null,
    textoConfirmar,
    textoCancelar,
    desabilitado = false,
    aoConfirmar,
  }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());
  const confirmarVisivel = $derived(textoConfirmar ?? t(dicio, 'ajustes.confirmar'));
  const cancelarVisivel = $derived(textoCancelar ?? t(dicio, 'ajustes.cancelar'));

  let aberto = $state(false);

  function abrir(): void {
    aberto = true;
  }

  function cancelar(): void {
    aberto = false;
  }

  function confirmar(): void {
    aberto = false;
    void aoConfirmar();
  }
</script>

<Botao variante="perigo" {desabilitado} aoClicar={abrir}>{rotulo}</Botao>

{#if aberto}
  <Dialogo
    {titulo}
    {descricao}
    {consequenciaTitulo}
    {consequenciaTexto}
    textoConfirmar={confirmarVisivel}
    textoCancelar={cancelarVisivel}
    tomConfirmar="perigo"
    aoConfirmar={confirmar}
    aoCancelar={cancelar}
  />
{/if}
