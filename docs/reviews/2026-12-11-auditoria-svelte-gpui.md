# Auditoria Svelte+CSS × GPUI — 2026-12-11

Método: 3 agentes `muse-ember-1.1 --reasoning-effort max` somente-leitura
(shell/layout, rotas principais, player/settings), comparando
`talune-app/client/src` (+ `styles/*.css`) com `crates/app/src`.
Vereditos PRESENTE/PARCIAL/FALTANDO com `file:line` nos dois lados.

## Críticos (consolidados, ranqueados)

### Shell
1. Titlebar customizada inexistente (`App.svelte:314-318`); GPUI usa titlebar nativa.
2. Sidebar sem recolher/expandir (`Sidebar.svelte:394-403,581-594`, persiste `talune.barra-lateral-recolhida`); GPUI só desenha o glifo.
3. Navegação da sidebar sem scroll (`Sidebar.svelte:596-608`): janela baixa corta miolo e rodapé some.
4. Player com fundo errado: compacta do Svelte usa `surface #18181B` (`base.css:33-35`); GPUI usa `#000`.
5. Troca de rota sem zerar scroll nem restaurar foco (`App.svelte:102-110,237-240`).
6. Sem atalhos globais (Espaço play/pause, `M` mudo, Tocando Agora) ignorando campos de texto.

### Home/Detail/Search
7. Trilho sem rolagem horizontal com snap (`Trilho.svelte:387-399`); GPUI é `h_flex` estático.
8. Cartão sem formas por tipo: artista círculo, vídeo 16:9 (`Cartao.svelte:141-148`); `Card` nem tem `tipo`.
9. Sem play-on-hover do cartão (pill branca 36px, `Cartao.svelte:165-200`); clique só abre Detail.
10. Sem selo de explícito no cartão, e o `filter_explicit` de Ajustes nunca é aplicado.
11. LinhaFaixa sem grade de colunas/cabeçalho, estados (tocando/selecionada), play no hover, menu de contexto.
12. Detail perde id/tipo/capa: `View::Detail(String)` + `fake::album_tracks()`; sem cabeçalho de artista, metadados reais, ações (Reproduzir/Aleatório/Seguir), edição de playlist.
13. Explore usa trilhos da Home (fonte errada); Feed sem agrupar (Este mês/Mês passado/Anteriores).
14. Search filtra localmente os rails; a API real (`tidal/search.rs:29`) nunca é chamada; sem escopo Catálogo/Biblioteca.

### Player/Settings
15. Volume decorativo: sem estado/drag/wheel/mudo real.
16. Qualidade: sem folha no player, sem tier `HIGH`, e `settings.quality` é ignorada — o resolver fixa `Lossless` (`play.rs`).
17. Sem lista/seleção de dispositivo de saída (ALSA `DeviceChoice::Default` fixo).
18. Tocando Agora sem abas Fila/Letras/Compartilhar, sem fundo com capa borrada, sem modal/Esc; letras sem sincronia (timestamps, linha ativa, clique = seek).
19. Fila sem fonte real/seções/drag/menu por faixa; sem rota Queue.
20. Settings sem as 7 seções (conta/áudio/aparência/idioma/janela/integrações/sobre) nem busca.

## Importantes (resumo)

Tipografia sem tokens (clamps/tracking/line-height), símbolo swave 18px vs 24px
e sem hover, scrollbar sem estilo, "Ver tudo" sem texto, teto de 50 itens por
trilho, capa do cartão fixa 176px (não proporcional), número da faixa sem
zero à esquerda, miniatura da linha 40px vazia vs 32px com imagem, play da
capa do Detail, seguidores do artista, PlayerPill/flutuante, qualidade por
tier no trilho de progresso.

## Presente e correto (amostra)

Estrutura da casca e paddings (20/24), trilho 240px com borda hairline,
cabeçalho da sidebar, player 88px em 3 zonas, tokens de cor/tamanho,
capas reais via `img()`, sessão/`--play`, settings atômicas.

## Ordem de ataque sugerida

1. Search real + Detail por tipo com metadados (mata 12+14).
2. Trilho rolável + cartão por tipo + play-on-hover + explícito (7–10).
3. LinhaFaixa completa (11).
4. Player: qualidade aplicada + folha, volume e dispositivo reais (15–17).
5. Settings em 7 seções (20), sidebar recolhível (2), titlebar (1).
