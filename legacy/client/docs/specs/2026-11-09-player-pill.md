# Spec — Player pill central (mini-player desktop)

Data: 2026-11-09. Status: revisada em 2026-11-09 após feedback do dono (pill
compacta; modo padrão restaurado). Esta versão descreve o que ficou.
Escopo: só UI desktop (Windows WebView2, macOS WKWebView). Sem código nesta spec. Sem mudança de contrato, core, áudio ou token nesta spec.

## 1. Objetivo

Pill flutuante central, compacta, com hierarquia do Apple Music (só hierarquia; sem asset, marca ou código copiado). Altura ~3,75rem (antes 5,5rem+). Largura máxima `rail * 4` (`token-pendente`).

Esquerda: transporte (embaralhar, anterior, tocar/pausar, próxima, repetir). Centro: LCD com capa pequena (`cover-row`), título, artista — álbum e progresso fino na borda inferior do LCD (tempos só no hover/foco). Direita: volume (popup), fila (glifo `queue`), selo de qualidade.

## 2. Modos

- `compacta` (padrão): `PlayerBar`, restaurada ao estado anterior à pill. Nenhuma mudança visual ou de comportamento além do volume (§4).
- `completa` (pill): `PlayerFlutuante` > `PlayerPill`. Componente próprio; `PlayerBar` não serve mais a pill (o ramo `completa` dele é código morto a remover em limpeza).

## 3. Regras duras (ADR 0005)

A UI envia intenções e exibe o que o core devolve (R1–R3). Campo ausente esconde (R8): favoritar, reticências, letra e dispositivo saíram da pill em vez de ficar desabilitados. Continuam na `PlayerBar` compacta.

## 4. Volume

- Clique no ícone abre o popup com o trilho vertical. Sem duplo clique e sem atraso (`INTERVALO_DUPLO_CLIQUE_MS` removido).
- Dentro do popup há um botão só de ícone que alterna mudo (`aria-label` "Silenciar"/"Restaurar som", `aria-pressed`).
- Rolar até zero funciona no ícone e nos trilhos.
- Modo horizontal (slider sempre visível, container ≥ 720): o ícone ao lado do slider alterna mudo.
- Na pill o volume sempre usa o popup (slot estreito).
- Mantidos: volume persistido, trava do engine respeitada, motivo/erro no popup.

## 5. Larguras

Container `pill`, por container query. Abaixo de 44rem (`token-pendente`) saem embaralhar e repetir. Volume, fila e selo nunca saem; com faixa tocando o selo é sempre visível. Sem faixa (`idle`): só o LCD "Nada tocando", sem transporte nem lado direito.

## 6. Estados e movimento

Erro de reprodução: `role=alert` abaixo da linha; progresso fino sai. Carregando: `aria-busy`, título atenuado. Hover/press nos botões por overlay de token. Transições (botões, largura da pill, thumb do trilho, popup) só sem `prefers-reduced-motion: reduce`.

## 7. Acessibilidade

Transporte é `group` "Transporte"; progresso e volume seguem `slider` via `Trilho`; selo com `aria-haspopup`/`aria-expanded`; fila com `aria-expanded`. Teclado: transporte → LCD (links) → progresso → volume → fila → selo. Anel de foco por token.

## 8. Tokens pendentes (pedido ao talune-design)

1. Largura máxima da pill (hoje `rail * 4`).
2. Limiar de container da pill estreita (hoje 44rem).
3. Tamanho de capa menor que `cover-row` para o LCD, se o design quiser menos de 2,5rem.
4. Largura do slider horizontal do volume (hoje soma de `space`).

## 9. Critérios de aceite

1. Modo padrão idêntico ao anterior à pill (`PlayerBar` restaurada; testes antigos verdes).
2. Clique no ícone de volume abre o popup na hora; popup tem botão-ícone de mudo sem texto; horizontal alterna mudo no ícone.
3. Selo visível com faixa tocando em todas as larguras; fila usa `queue`.
4. LCD mostra artista — álbum só quando o álbum existe e, abaixo, a mesma linha de origem da fila da barra (`FaixaAtual`, `linhaDaOrigem`), sem lógica própria ([spec](2026-11-11-historico-completo-e-recentes-cinco-mais-um.md) §2).
5. Gate: `check`, `test`, `build`, `lint:css` verdes; nenhum literal visual.

## 10. Fora de escopo

Contrato, core, áudio nativo, tokens finais, habilitar favoritar/letra/dispositivo, atalhos globais, mobile/TV.

## 11. Posição no grid do shell

- `compacta` (barra no rodapé): linha própria da casca, na largura inteira, abaixo do trilho, do conteúdo e do painel da fila (linha 2; linha 3 quando a barra de título do Windows ocupa a linha 1). Trilho, conteúdo e fila terminam no topo da barra porque a linha do grid termina ali. Nenhuma margem, padding ou variável (`--fila-recuo`, reserva no trilho, no conteúdo ou no `main`) compensa a altura da barra.
- `completa` (pill): continua na linha e na coluna do conteúdo, `sticky` embaixo, sobrepondo o fim do conteúdo, que reserva o espaço no `main`. O trilho vai até o inferior.
- A altura medida do reprodutor (`--reprodutor-altura`, `ResizeObserver`) continua escrita na casca, mas serve só ao painel da fila sobreposto (abaixo de `64rem`), que não pertence ao grid.
- Verificado em Chrome headless (Vite + `mockIPC`), 1280 e 900 px, nas duas variantes e com a linha de janela customizada simulada por `data-janela`: a fila ancorada termina no topo da barra; a sobreposta termina acima dela.
