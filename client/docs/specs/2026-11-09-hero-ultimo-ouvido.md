# Herói com o último conteúdo ouvido

Data: 2026-11-09.

## Contexto

O herói "Continuar" da Home mostrava `trilhos[0].items[0]`, o primeiro item da
primeira seção da home do TIDAL. Não era o que o usuário ouviu por último. O
core já grava a origem de cada reprodução (`recent_origins`) e responde
`library.recents`, mas o shell não tinha comando para isso e a UI nunca pedia.

## Decisão

- Shell: comando `library_recents`, 1:1 com `library.recents`. Parâmetros
  `dayLimit` e `entryLimit` opcionais; resposta `LibraryRecentDay[]` em camelCase,
  na ordem da wire (dia mais novo primeiro). Modo fake devolve lista vazia.
  Capability `allow-library-recents`.
- UI: `itemDoUltimoOuvido` (`src/lib/ipc/recentes.ts`) escolhe a primeira
  entrada com `itemId` e `itemType` em `album`, `artist`, `playlist` ou `track`,
  percorrendo dias e entradas na ordem recebida. Mix, rádio e entradas sem id
  são puladas. A ordenação e a elegibilidade (tempo mínimo de escuta) são do
  core; a UI só escolhe o primeiro item tocável.
- Home: com sessão, o herói usa o último ouvido. Sem histórico, sem sessão ou
  com erro do comando, cai no item do TIDAL, como antes.
- Os botões do herói seguem o contrato anterior: "Continuar" toca e "Ver
  detalhe" abre o item.

## Fora de escopo

- Posição de retomada da faixa (`posicaoMs`): o core não expõe.
- Atualização ao vivo pelo evento `talune://library-recents-changed`: o herói
  recarrega ao montar a Home e quando a sessão muda.
- Playlist e mix: `tocarCartao` ainda trata playlist como álbum e cai no
  detalhe em caso de falha. Mix e rádio entram na etapa de Mixes e rádios.

## Testes

- `recentes.test.ts`: sem histórico, primeira entrada, entradas puladas e
  dia anterior.
- `engine.rs`: mapeamento de dias e entradas e recusa de resultado fora do
  contrato.
