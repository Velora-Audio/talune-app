# Busca por escopo, tipos, ordenação e filtros — protocolo v1.9

Data: 2026-11-01. Status: implementado no contrato, no core e no engine Windows,
hoje arquivado.

## 1. Motivo

A busca do v1.8 só aceitava `query` e `limit` e sempre consultava o catálogo. O
cliente precisa da mesma superfície para a biblioteca local, com filtros
combináveis e ordenação, no formato de busca de um cliente de referência
externo.

A mudança é aditiva: `query` e `limit` continuam iguais, todos os campos novos
são opcionais e o resultado mantém `SearchResults` do core.

## 2. Request

```json
{
  "query": "bob",
  "limit": 25,
  "scope": "library",
  "types": ["tracks", "albums", "artists", "playlists"],
  "sort": "listen",
  "reverse": true,
  "filters": {
    "favorites": true,
    "downloaded": true,
    "hires": true,
    "label": "Columbia",
    "artist_id": "80",
    "genre": "rock"
  }
}
```

| Campo | Tipo | Default | Regra |
| --- | --- | --- | --- |
| `query` | string não vazio | obrigatório | ausente ou vazio devolve `invalid_request` |
| `limit` | inteiro | 5 | 1 a 100 por tipo; fora da faixa devolve `invalid_request` |
| `scope` | string | `catalog` | `catalog` ou `library`; outro valor devolve `invalid_request` |
| `types` | lista de string | todos | `tracks`, `albums`, `artists`, `playlists`; valor desconhecido é ignorado |
| `sort` | string | `relevance` | ver §4; valor desconhecido devolve `invalid_request` |
| `reverse` | booleano | `false` | inverte a ordem efetiva |
| `filters` | objeto | ausente | ver §5; chave desconhecida é ignorada |

O default de `limit` continua 5, igual ao engine v1.8. A faixa 1..100 passa a
ser validada: antes o engine cortava em `u32::MAX`.

## 3. Escopos

### 3.1 `catalog`

Busca remota pela API v1 (`search_all`), uma chamada por request. `types`
restringe as seções devolvidas. `sort` diferente de `relevance` degrada para
`relevance`; `reverse` é ignorado. Filtros de biblioteca não existem no
catálogo e são ignorados, nunca simulados.

### 3.2 `library`

Busca no SQLite local (`favorites`, `downloads`, `play_history`). A consulta
lexical ignora acento e caixa com o mesmo ranking do catálogo (classe léxica do
`talune-api`: exato, prefixo, todas as palavras, substring). `types` filtra
`entity_type`; `sort` e `reverse` ordenam o conjunto filtrado; `limit` corta cada
seção depois do total.

Consulta vazia não chega ao core pelo contrato, mas a API local devolve
resultado vazio para ela. Para navegar sem texto, o cliente usa `library.query`.

## 4. Ordenação

| `sort` | Chave local | Catálogo |
| --- | --- | --- |
| `relevance` | score lexical, depois título | usado |
| `added` | `created_ms` decrescente | degrada para `relevance` |
| `updated` | `synced_at` decrescente | degrada para `relevance` |
| `alphabetical` | `title` sem caixa | degrada para `relevance` |
| `release` | `release_date` decrescente, ausente por último | degrada para `relevance` |
| `artist` | nome do artista (`subtitle`), depois título | degrada para `relevance` |
| `label` | `label`, ausente por último | degrada para `relevance` |
| `random` | hash estável de `seed`, tipo e id | degrada para `relevance` |
| `listen` | `MAX(played_at)` decrescente, nunca tocado por último | degrada para `relevance` |

`reverse` inverte o comparador inteiro, inclusive a posição dos valores
ausentes. Empate sempre resolve por título e id, para a ordem ser estável.
Só faixa tem histórico de audição; álbum, artista e playlist ficam sem chave em
`listen` e ordenam por título.

`random` usa o `id` do request como seed. A mesma request reproduz a mesma
ordem; uma request nova pode mudar o sorteio. Não existe paginação de busca no
v1.9, então a seed não precisa viajar no wire.

## 5. Filtros

| Filtro | `catalog` | `library` |
| --- | --- | --- |
| `favorites` | ignorado | aceito e sem efeito: todo item da biblioteca é favorito |
| `downloaded` | ignorado | `downloads`; em faixa pelo `track_id`; em álbum/artista por faixa favoritada e baixada do álbum/artista; playlist não tem mapa e devolve vazio |
| `hires` | ignorado | `favorites.audio_quality = 'HI_RES_LOSSLESS'` |
| `label` | ignorado | igualdade em `favorites.label` |
| `artist_id` | ignorado | `favorites.artist_id`, ou o próprio artista quando `types` inclui `artists` |
| `genre` | ignorado | ignorado: a biblioteca não guarda gênero |

Filtros booleanos são opt-in: `true` restringe, `false` e ausente não
restringem. Filtros combinam com E. O catálogo não finge filtro que não tem: a
resposta volta sem o recorte e a spec registra a degradação.

## 6. Resposta

O resultado continua `SearchResults` do core, sem campo novo:

```json
{
  "tracks": [{"kind": "Track", "id": "3001", "title": "Faixa", "subtitle": "Artista — Álbum", "popularity": 0.0}],
  "albums": [],
  "artists": [],
  "playlists": [],
  "top": {"kind": "Track", "id": "3001", "title": "Faixa", "subtitle": "Artista — Álbum", "popularity": 0.0},
  "total_tracks": 1,
  "total_albums": 0,
  "total_artists": 0,
  "total_playlists": 0
}
```

- `kind` é o código aberto `Track`, `Album`, `Artist` ou `Playlist`.
- `total_*` conta o conjunto filtrado antes de `limit`, por tipo.
- `top` é o maior score com classe pelo menos substring; `null` quando nada
  atinge essa classe.
- Resultado local usa `popularity: 0.0`; o campo existe porque o tipo é o mesmo
  do catálogo.
- `limit` corta cada seção, não o total geral.

O schema mantém `query`, `total` e `sections` como propriedades opcionais para
os fixtures v1.6 continuarem válidos. O engine v1.9 não emite esses campos na
busca; `sections` continua sendo o formato de `catalog.*`.

## 7. Validação

| Situação | Erro |
| --- | --- |
| `query` ausente, vazia ou não string | `invalid_request` |
| `limit` menor que 1 ou maior que 100 | `invalid_request` |
| `scope` desconhecido | `invalid_request` |
| `sort` desconhecido | `invalid_request` |
| `filters` com tipo errado | `invalid_request` |
| `types` desconhecido | ignorado |
| chave desconhecida em `filters` | ignorada |
| `filters` desconhecido no escopo | ignorado |

## 8. Responsabilidade por camada

- `talune-protocol`: campos, códigos de `scope`, `types` e `sort`, schema,
  fixtures e esta spec.
- `talune-core`: `SearchResults::from_entries` e `retain_types` no `talune-api`;
  `Library::search` no `talune-library`, com filtros no SQL e ordenação em Rust.
- `talune-core/crates/talune-engine-dispatch` (planejado): valida params, escolhe
  `V1Client::search_all` ou `Library::search`, passa o `id` do request como seed
  e devolve `SearchResults`. O root só transporta o resultado; não interpreta
  domínio.

## 9. Fixtures

- `fixtures/requests/search.json`: request v1.8, só `query` e `limit`.
- `fixtures/requests/search.catalog.json`: escopo catálogo com `types`.
- `fixtures/requests/search.library.json`: escopo biblioteca com todos os
  filtros, `sort` e `reverse`.
- `fixtures/responses/search.json` e `search.sections.json`: envelope v1.6
  preservado.
- `fixtures/responses/search.catalog.json` e `search.library.json`: forma real
  de `SearchResults`.

## 10. Decisões

1. `limit` default 5 mantém o comportamento do engine v1.8; mudar o default
   seria mudança silenciosa de resultado.
2. `scope` e `sort` desconhecidos são erro no servidor. Código é aberto no
   wire, mas o servidor só aceita o que implementa.
3. `favorites` é aceito e não restringe nada na biblioteca; não existe estado
   "não favorito" no espelho local.
4. `genre` fica no contrato como reservado. O catálogo v1 não expõe gênero e a
   biblioteca não tem coluna; implementar exigiria fonte nova.
5. `downloaded` em playlist devolve vazio porque não existe tabela de faixas
   por playlist; inventar interseção seria mentira.
6. `random` usa o `id` do request como seed. Paginação de busca fica fora do
   v1.9. Registro em `2026-11-04-params-and-seq.md`: enquanto o payload não
   tem `seed`, o engine usa `seed = 0` (ordem estável por consulta na mesma
   biblioteca); `seed` opcional aditiva fica recomendada para a próxima
   minor.
7. `reverse` no catálogo é ignorado; a API remota não tem ordenação reversa
   estável.
8. A resposta não ganha campo: `total_*` e `top` já existiam no core.
9. Sem capability nova. Cliente v1.9 lê `hello.protocol.minor` e só envia
   `scope`, `types`, `sort`, `reverse` e `filters` para servidor com minor pelo
   menos 9. Servidor v1.8 ignora campo desconhecido e responde só catálogo, o
   que seria escopo errado silencioso.

## 11. Pendências

- Paginação de busca (`offset`/cursor) para biblioteca e catálogo.
- `genre` no catálogo e na biblioteca, se houver fonte estável.
- Playlist com tabela de faixas para `downloaded` e shuffle offline.
- Correção de consulta (`did you mean`) no escopo biblioteca.
