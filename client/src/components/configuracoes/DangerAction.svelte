<script lang="ts">
  import Botao from '../comum/Botao.svelte';
  import Dialogo from '../comum/Dialogo.svelte';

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
    textoConfirmar = 'Confirmar',
    textoCancelar = 'Cancelar',
    desabilitado = false,
    aoConfirmar,
  }: Propriedades = $props();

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
    {textoConfirmar}
    {textoCancelar}
    tomConfirmar="perigo"
    aoConfirmar={confirmar}
    aoCancelar={cancelar}
  />
{/if}
