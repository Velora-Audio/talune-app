# Lyrics panel

Painel de letra sincronizada no now playing.

## Anatomia

Lista de linhas com destaque na linha atual; cabeçalho com título da
faixa e ação de buscar letra; rodapé com fonte da letra.

## Medidas

Largura máxima `size.lyricsPanel` 560. Linha atual 16 demi; demais
linhas em 30–40% branco. Espaçamento entre linhas 12.

## Tokens

`size.lyricsPanel`, `type.sizeBody` 16, `type.weightDemi` 600 na linha
atual, `color.lyricsInactive` nas demais, `motion.base` 200 ms no
realce da linha.

## Estados

- Sincronizada: destaque acompanha a posição com rolagem suave.
- Estática: texto corrido sem destaque, com rolagem manual.
- Buscando: spinner após 300 ms.
- Sem letra: vazio explicativo com ação de buscar.
- Instrumental: selo de faixa instrumental, sem lista.
- Erro: mensagem com retry.

## Comportamento

Clique numa linha busca a posição (quando sincronizada). Rolagem
manual pausa o acompanhamento e mostra botão "Sync Lyrics" para voltar;
nada se destaca antes da primeira linha. Linha instrumental vazia mostra
banda tocando. Fullscreen usa o mesmo conteúdo do painel. Escape sai do
fullscreen. Sem rede mostra aviso de offline com retry; skeleton de 8
linhas enquanto busca. Respeita `prefers-reduced-motion`: troca de linha
vira corte.

## Acessibilidade

Lista com linha atual marcada via `aria-current`. Texto selecionável.
Tamanho mínimo 16 sem redução por zoom de layout.
