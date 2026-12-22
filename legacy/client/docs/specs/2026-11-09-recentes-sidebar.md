# Recentes na sidebar

Data: 2026-11-09. Repo: `talune-client` (worktree `wt/client-recentes-spec`,
branch `docs/spec-recentes`). Wire: 1.19 (`library.recents`, em escrita na
branch `feat/wire-1-19` do protocolo). Base: `2026-11-09-colecao-biblioteca.md`,
`2026-11-08-origem-da-fila-na-barra.md`, `2026-11-08-capas-por-esquema-local.md`.
Skills: `spec-driven-development`, `ux-design`.

## 1. Objetivo

Seção "Recentes" na sidebar, no estilo da lista Recentes da biblioteca do
Spotify: cada linha tem miniatura, título, subtítulo com tipo e dono, e
contagem discreta de reproduções. A seção exibe o que o core devolve; ordem,
contagem, filtro de origem e elegibilidade de play moram no core (R1/R2) e na
spec `talune-core/docs/specs/2026-11-09-recents-by-origin.md`.

## 2. Posição

A seção entra imediatamente abaixo do grupo principal (Música, Explorar,
Feed) e antes da Coleção:

1. Grupo principal (Música/Explorar/Feed)
2. **Recentes** (nova)
3. Coleção
4. Suas playlists

A âncora são os dois marcos (fim do principal, início da Coleção),
independente do formato interno da Coleção — convive com a mudança em curso
(quatro itens visíveis + "Ver mais opções") sem acoplamento: Recentes não lê
nem altera o estado da Coleção.

## 3. Fonte de dados (shell)

Um comando, 1:1 com o método do wire (R5):

| Comando | Wire | Parâmetros | Resultado |
| --- | --- | --- | --- |
| `library_recents` | `library.recents` | `entry_limit?`, `day_limit?` | dias com entradas |

- Sidebar chama `entry_limit: 6` (sem `day_limit`: padrão 7 do core).
- Página `/recents` chama `entry_limit: 50`.
- Entrada em `src-tauri/commands.rs`, `src-tauri/build.rs` e
  `allow-library-recents` na capability, na mesma ordem de `COMMANDS`.
- Sem o método ou sem a capability, a seção não aparece — sem placeholder,
  sem esqueleto permanente, sem dado simulado (R8).
- O fake do shell responde com 6 entradas sintéticas só para
  desenvolvimento local.

## 4. Forma dos dados

O core devolve dias com entradas ordenadas (`date` decrescente; entradas por
`last_played_at` decrescente). O cliente achata (`flatMap`) preservando a
ordem — mapeia, nunca ordena (R1). Cada entrada:

| Campo | Uso |
| --- | --- |
| `kind` | mapeado para rótulo de tipo via i18n (Álbum, Playlist, Artista) |
| `title` | título da linha |
| `item_type`, `item_id` | destino do link e formato da miniatura |
| `owner` | segunda parte do subtítulo quando presente |
| `plays` | contagem discreta de reproduções |
| `tracks` | (reservado; página `/recents` pode mostrar "N faixas") |
| `last_played_at` | (reservado; sem exibição de data na sidebar) |

Subtítulo: `"{Tipo}"` quando sem dono; `"{Tipo} • {dono}"` quando com dono;
kind `artist` mostra só `"Artista"`. O cliente não deriva dono nem tipo de
outro campo (R2).

## 5. Anatomia da linha

Link para `#/detail/<item_id>?tipo=<item_type>` (mesmo padrão da linha de
origem da barra do player; mix aponta como playlist):

- Miniatura de 32 px: quadrada para álbum/playlist, redonda quando
  `item_type == "artist"`. Capa via esquema `talune-cover`
  (`image/{size}/{image_id}`, spec de capas); sem `image_id`, espaço de capa
  com ícone do tipo (R8: sem inventar URL).
- Título em uma linha com ellipsis; subtítulo em tom muted.
- Contagem discreta (`plays`) em fonte mono, com texto acessível
  "N reproduções" — visível mas secundária, sem competir com o título.
- Estado tocando agora: `aria-current="true"` + indicador, quando a chave
  `(kind, item_id)` da linha iguala o `source` vigente do `status`. É
  exibição a partir de dois fatos do core, não regra.
- Passar o mouse ou focar revela botão de tocar: envia `queue_play_list`
  com o `source` da origem (kind/title/item_type/item_id do core, nunca
  derivado na UI).

## 6. Sidebar recolhida

Só miniaturas, na mesma coluna dos ícones recolhidos; cada uma com
`title` e `aria-label` `"{título}, {subtítulo}"`. O botão de tocar e a
contagem ficam indisponíveis no modo recolhido (sem espaço, sem hover).

## 7. "Ver todos" e página `/recents`

Abaixo das 6 linhas, item "Ver todos" (`#/recents`, estilo de linha de
navegação com contagem do total devolvido). A página `/recents` lista o
resultado de `entry_limit: 50` com a mesma anatomia de linha, em lista
rolável; sem paginação incremental (o teto é o do contrato).

## 8. Menu de contexto

Item "Remover dos recentes" — só quando o wire tiver o método (ver §12).
Sem método, sem menu e sem item desabilitado decorativo (R8). Nesta fatia:
nenhum menu.

## 9. Estados

| Estado | Desenho |
| --- | --- |
| Carregando | 6 linhas de esqueleto no formato da linha (miniatura + 2 barras) |
| Vazio | texto honesto: "Nada por aqui ainda — o que você tocar aparece aqui." Sem CTA falso; link "Explorar" opcional para a rota existente |
| Erro | mensagem curta + "Tentar de novo" (repete `library_recents`) |
| Sem sessão | seção oculta (recents é histórico local por conta; sem conta, sem seção) |
| Sem método/capability | seção oculta (R8), idêntico a sem sessão para a UI |

## 10. Acessibilidade

- `<section aria-labelledby>` com heading "Recentes"; lista em `<ul>`.
- Linha atual do detalhe aberto usa `aria-current="page"`; linha tocando
  agora usa `aria-current="true"` com rótulo "Tocando agora".
- Teclado: links e botões de play visíveis entram no `moverFoco` existente da
  sidebar (setas/Home/End); rail recolhida tira o play da lista. Revisão
  2026-11-16 de `2026-11-14-play-nos-tocados-recentes.md` §5.
- `prefers-reduced-motion: no-preference` para qualquer transição do botão
  de tocar; foco visível segue o padrão da sidebar.
- Contraste de subtítulo e contagem segue os tokens de texto muted.

## 11. Atualização

Refetch em: montagem da sidebar; cada `library.recentsChanged` (quando o
evento existir). Interim, sem o evento: refetch quando o `source` do
`status` muda de origem (troca de álbum/playlist/artista), nunca por
temporizador. Sem otimismo: a linha nova aparece quando o core devolver.

## 12. Dependência exata da wire 1.19

Coberto pelo rascunho (`feat/wire-1-19`, `2026-11-09-v1-19.md` §5):
`library.recents { day_limit?, entry_limit? }`, resultado em dias com
`kind/title/item_type/item_id/owner/plays/tracks/last_played_at`,
capability `library`, kinds extensíveis, `unknown` preservado.

## 13. Pedido ao protocolo

O rascunho da 1.19 não cobre três necessidades da sidebar. Propostas (adição
apenas, sem quebra):

1. **`image_id?` opcional na entrada de `library.recents`.** Identificador
   de capa (mesma semântica de `CatalogItem.imageId`), resolvido pela UI via
   esquema `talune-cover`. Sem ele a linha mostra espaço de capa. Forma:
   `"image_id": "…"`, omitido quando desconhecido.
2. **`library.recentsRemove { kind, item_id }` → `{ removed: bool }`.**
   Apaga a linha do agregado sem tocar o bruto. Erros: `invalid_request`
   (kind vazio ou sem `item_id`), capability `library` (mesma da leitura;
   sem capability nova). Base do menu de contexto do §8.
3. **Evento `library.recentsChanged {}`.** Notificação sem payload após
   upsert ou poda do agregado; o cliente refaz `library.recents`. Base do
   §11; sem ele vale o interim por mudança de `source`.
