<script lang="ts">
  import { salvos } from '../../lib/salvos.svelte';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import BotaoIcone from './BotaoIcone.svelte';

  const tocador = getTocador();
  const vazio = $derived(tocador.faixaId === '');
  const base = $derived(tocador.salvaFaixa);
  const salva = $derived(salvos.estado('track', tocador.faixaId, base));
  const pendente = $derived(salvos.pendente('track', tocador.faixaId));
</script>

<BotaoIcone
  rotulo={salva ? 'Remover dos favoritos' : 'Favoritar faixa'}
  nome="favorito"
  foco="tocador-favorito"
  pressionado={salva}
  acento={salva}
  desabilitado={vazio || pendente}
  motivo={vazio ? 'Nada tocando' : undefined}
  aoAcionar={() => void salvos.alternar('track', tocador.faixaId, base)}
/>
