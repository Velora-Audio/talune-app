<script lang="ts">
  import Vazio from './Vazio.svelte';
  import { engineIndisponivel } from '../../lib/ipc/falha';

  interface Propriedades {
    mensagem: string;
    offline?: boolean;
    titulo?: string | null;
    aoTentarDeNovo?: (() => void) | null;
  }

  let {
    mensagem,
    offline = false,
    titulo = null,
    aoTentarDeNovo = null,
  }: Propriedades = $props();

  const semConexao = $derived(offline || engineIndisponivel(null, mensagem));
  const tituloVisivel = $derived(
    semConexao ? 'Engine indisponível' : (titulo ?? 'Não foi possível carregar'),
  );
</script>

<div class="falha" role="alert" data-offline={semConexao ? '' : undefined}>
  <Vazio
    tom="erro"
    titulo={tituloVisivel}
    corpo={mensagem}
    acaoRotulo={aoTentarDeNovo ? 'Tentar de novo' : null}
    aoAcao={aoTentarDeNovo}
  />
</div>
