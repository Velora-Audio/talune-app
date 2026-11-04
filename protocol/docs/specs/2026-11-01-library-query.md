# Spec: `library.query` e playback da biblioteca

Data: 2026-11-01. Protocolo alvo: v1.8 (aditivo). Crate: `0.6.0`.

## 1. Objetivo

Entregar à UI uma listagem paginada da biblioteca local e fechar o caminho de
playback que o app precisa para tocar uma faixa, pausar, retomar, buscar
posição, avançar e voltar.

A UI tem design próprio em `talune-design`. A entrega é a API de leitura e o
comportamento real do engine; as telas consomem o contrato depois.

## 2. Contrato

Método novo, aditivo:

```
library.query
  params: { kind: "albums" | "artists" | "tracks" | "playlists" | "favorites",
            limit?: u32, offset?: u32, sort?: string }
  result: { items: [CatalogItem], total: u64 }
```

- `kind` é obrigatório. `favorites` devolve as faixas favoritas.
- `limit` vai de 1 a 100; ausente vale 50.
- `offset` começa em 0; ausente vale 0.
- `sort` aceita `added`, `alphabetical`, `release` e `artist`; ausente ou
  desconhecido degrada para `added`.
- `total` é o número de itens que satisfazem o `kind`, antes da paginação.
- `items` usa `CatalogItem`; `type` é o singular do `kind`:
  `album`, `artist`, `track`, `playlist`. `favorites` usa `track`.
- `image_id` só aparece quando o banco tem um identificador de capa real.
  Nunca é montada URL, token ou URL assinada.
- Consulta vazia devolve `items: []` e `total: 0`, nunca erro.
- `kind` desconhecido devolve `invalid_request`.
- `limit` fora de 1..100 devolve `invalid_request`.

Campos aditivos no evento `playback.state` (v1.8):

```json
{"status":"Playing","buffering":false,"position_ms":42000,"duration_ms":215000}
```

`position_ms` e `duration_ms` são opcionais. Evento de engine v1.7 ou anterior
continua válido sem os dois.

## 3. Ordenação

| `sort` | Ordem |
| --- | --- |
| `added` | `created_ms` decrescente; desempate por `entity_id` |
| `alphabetical` | `title` sem diferenciar maiúsculas; desempate por `entity_id` |
| `release` | `release_date` decrescente; sem data vai para o fim; desempate por título |
| `artist` | artista (subtítulo) sem diferenciar maiúsculas; desempate por título |

`release` usa a data completa quando existe. A UI deriva o ano da data.

Para `artists`, `artist` ordena pelo próprio nome. Para `tracks` e `albums`,
ordena pelo artista do subtítulo. Para `playlists`, pelo dono ou subtítulo.

## 4. Mapeamento no core

O banco `favorites` passa a guardar os campos necessários para a listagem,
além dos que já existiam. Schema `user_version = 3`.

| Campo | Origem no sync | `CatalogItem` |
| --- | --- | --- |
| título | `title` ou `name` | `title` |
| artista | `artist.name` ou primeiro de `artists` | `subtitle` |
| capa | `cover`, `squareImage` ou `picture` | `image_id`, só se não vazio e sem `://` |
| ano | `releaseDate` | `release_date` |
| duração | `duration` em segundos | `duration_ms` |
| explicit | `explicit` | `explicit` |
| descrição | `description` ou `bio` | `description` |
| contagem | `numberOfTracks` | `item_count` |
| álbum | `album.id` | `album_id` |
| artista (id) | `artist.id` | `artist_id` |
| qualidade | `audioQuality` | `quality` |

Álbum: título, artista em `subtitle`, ano em `release_date`, contagem em
`item_count`.
Artista: nome, imagem em `image_id`.
Faixa: título, artista em `subtitle`, álbum em `album_id`, duração e explicit.
Playlist: nome, descrição, contagem em `item_count`.

`Library::open` e `Library::open_for_user` devolvem `LibraryError` tipado
quando o diretório, o SQLite ou o schema falham. `Library::query` devolve
`QueryPage { items, total }`.

## 5. Despacho e root

- `library.query` é mapeado pelo despacho portátil
  (`talune-engine-dispatch`, planejado).
- `library` já é capability desde a v1.0; nenhuma capability nova é anunciada.
- `previous` deixa de responder `unsupported_method`: volta uma faixa na fila;
  no primeiro item, reinicia a faixa atual.
- `playback.state` é emitido em play, pause, resume, seek, stop e troca de
  faixa, com posição e duração quando a faixa está carregada.
- `position` continua sendo o evento periódico enquanto `Playing`.

O player compartilhado em `talune-player` continua dono do áudio. O despacho só
mapeia o contrato; o root não interpreta domínio.

## 6. Testes

- Protocolo: fixtures de request e response, schema, roundtrip e teste de
  estabilidade de métodos/versão.
- Core: banco temporário com cada `kind`, paginação, as quatro ordenações e
  biblioteca vazia.
- Engine: dispatch com API falsa, validação de `limit`/`kind` e erro tipado.
- Player: eventos de estado com posição e duração em play, pause, resume, seek
  e troca de faixa, sem áudio real.

## 7. Limitações

- O banco local só tem o que o último `library.sync` gravou. Campo ausente na
  API fica ausente no item.
- Playlists não têm tabela de faixas local; `library.query` lista a playlist,
  não as faixas dela.
- O player bar do cliente ainda não consome `playback.state`; a UI desta rodada
  recebe o contrato, não a tela pronta.

## 8. Decisões em aberto

1. `library.query` não aceita filtro por rótulo, download ou qualidade. A UI
   pediu abas; filtros entram em um método aditivo futuro.
2. A ordenação `release` em faixas e playlists usa a data do próprio item
   quando existir; hoje o sync só preenche para álbuns.
3. `previous` no primeiro item reinicia a faixa atual em vez de parar. É a
   escolha do player; um comportamento de histórico exigiria fila de tocadas.
4. O sync grava `description` e `item_count` de playlist quando a API v1 os
   envia. Se não enviar, os campos ficam ausentes.
5. `image_id` usa o identificador de capa já devolvido pela API. O template de
   imagem continua vindo da página de catálogo; `library.query` não carrega
   `ImageTemplate`.
