# Spec — v1.24: escopo de contexto em `play` e `queue.shuffle`, e `queue.append`

Data: 2026-11-11. Protocolo alvo: **v1.24 (aditivo)**. Wire vigente: v1.23.
Crate: bump de MINOR quando entrar.

Revisa a spec `2026-11-02-queue-shuffle-scope.md`: o contrato é o mesmo campo
`scope`, mas a semântica muda em dois pontos pedidos pelo dono (embaralhar o
conteúdo do contêiner escolhido e remover o teto de 100) e o escopo passa a
valer também em `play`. A parte de `queue.append` é nova.

## 1. Problema

Hoje o cliente escolhe o item e monta a fila. Cada tela repete a decisão e o
resultado diverge: álbum sorteado toca em ordem, artista sorteado começa em
índice aleatório, coleção é cortada em 100. Além disso, não existe forma de
enfileirar sem substituir a fila: `queue.set` zera a seed e desliga o shuffle
em silêncio.

## 2. Decisão de produto

| View da coleção | Sorteio faz |
| --- | --- |
| Álbuns | escolhe 1 álbum e embaralha as faixas dele |
| Artistas | escolhe 1 artista e embaralha as faixas dele |
| Playlists | escolhe 1 playlist e embaralha as faixas dela |
| Faixas, Favoritos | embaralha a coleção inteira, sem teto |

O mesmo escopo vale para tocar em ordem (`shuffle: false`): escolhe um item e
usa a ordem de disco.

## 3. Contrato

### 3.1 `scope`

```
scope: {
  kind: "tracks" | "favorites" | "albums" | "artists" | "playlists",
  seed?: u32,        // seed do sorteio do item; ausente, usa a seed da ordem
  container?: i64    // fixa o item escolhido, dispensa o sorteio
}
```

- `kind` é string extensível; desconhecido responde `invalid_request`.
- `container` só é válido em `albums`, `artists` e `playlists`; nos demais
  responde `invalid_request`.
- Com `container`, o item não é sorteado: o engine usa exatamente aquele id.
  Isso permite repetir a escolha e tocar um álbum específico a partir de um
  cartão.
- `scope.seed` ausente cai na seed da ordem. Seed e item escolhido são
  reproduzíveis: mesma seed e mesma base ⇒ mesmo item.
- Não há teto de faixas. A fila por escopo tem as faixas que a base tiver.
- Sem `scope`, os dois métodos continuam com o comportamento atual.

### 3.2 `play` ganha `scope`

```
play
  params: {
    tracks: [i64],            // ignorado quando scope está presente
    index?: usize,
    shuffle?: bool,           // true: embaralha o conteúdo; false/ausente: ordem de disco
    scope?: { ... },
    source?: QueueSource,
    quality?, device?, autoplay?, exclusive?, start_seconds?, max_seconds?
  }
  result: { tracks: [i64], index: usize, seed?: u32, shuffled?: bool, source?: QueueSource }
```

- `play` com `scope` monta a fila a partir da base do escopo. `tracks` vazio é
  válido nesse caso.
- `shuffle: true` aplica `shuffle_tracks` com o pivô da faixa atual quando ela
  pertence à fila nova; `index` volta 0.
- `shuffle: false` mantém a ordem de disco e usa `index` (padrão 0).
- `source` devolvido carrega `kind`, `title`, `item_type` e `item_id` do item
  escolhido. O cliente não manda `source` quando manda `scope`.

### 3.3 `queue.shuffle` com `scope`

- Mesma resolução de base e de item do `play`.
- A ordem é sempre embaralhada; `seed` do topo é a seed da ordem, `scope.seed`
  é a seed da escolha.
- `pivot` continua valendo: faixa atual em primeiro quando pertence à fila.
- `source` e `scope` voltam na resposta.

### 3.4 `queue.get` devolve o escopo

`QueueSnapshot` ganha:

```
scope?: { kind, seed?, container? }
```

O campo é informativo e suficiente para refazer a escolha. `queue.unshuffle`
restaura a ordem original da base do escopo e mantém o item atual.

### 3.5 `queue.append`

```
queue.append
  params: { tracks: [i64], after?: i64 }
  result: QueueSnapshot
```

- Sem shuffle: insere as faixas no fim ou depois de `after`, preservando a
  ordem enviada.
- Com shuffle: gera seed nova e embaralha **só** o bloco inserido; a ordem já
  existente não muda. `after` ancora nas duas listas (original e efetiva).
- `tracks` vazio responde `invalid_request`.
- Id repetido já presente na fila é descartado (dedupe por id).

### 3.6 `queue.set` preserva o shuffle

- Se o shuffle está ativo e o novo conjunto de faixas é subconjunto do
  original, a seed e o escopo são preservados; a ordem efetiva é recalculada
  sobre o novo conjunto.
- Se entra faixa nova pelo `queue.set`, a fila é tratada como nova: seed e
  escopo são zerados, como hoje.
- Rearranjar ou remover item pela UI deixa de desligar o shuffle.

### 3.7 `library.recentAlbums` ganha `sort`

```
params: { limit?: u32, offset?: u32, sort?: "added" | "title" | "artist" }
```

- Ausente = `added` (comportamento atual).
- `title` e `artist` seguem `COLLATE NOCASE` com desempate por id, como a
  ordenação da biblioteca.
- Usado pela grade de Adições recentes; não muda o formato dos itens.

## 4. Erros

| Situação | Código |
| --- | --- |
| `kind` desconhecido, `container` em kind sem contêiner, `tracks` vazio em `append` | `invalid_request` |
| Base do escopo vazia (coleção sem o `kind`) | `not_found` |
| Item de `container` não pertence à base | `not_found` |
| Escopo precisa do catálogo e não há sessão | `unauthorized` |
| Escopo precisa do catálogo e o catálogo falha | `upstream` |

`not_found` e `unauthorized` não podem ser confundidos: coleção vazia não é
falta de sessão.

## 5. Compatibilidade

- Aditivo: campos opcionais. Engine v1.23 ignora `scope` e embaralha a fila
  enviada — por isso o cliente só envia `scope` com
  `hello.protocol.minor >= 24`; abaixo disso mantém o caminho explícito
  (pagina a base e envia `tracks`).
- `queue.append` só é chamado com `minor >= 24`. Sem ele, "tocar a seguir"
  fica escondido.
- Nenhuma capability nova; `playback` cobre fila e estado.
- `queue.get`, `queue.unshuffle` e `queue.set` não mudam de assinatura.

## 6. Persistência

`queue_state` grava `scope` junto de `seed`, `shuffled`, `original` e `source`
(a coluna já existe). Reiniciar o engine mantém a escolha, a ordem e o
desfazer. `queue.get` devolve o mesmo `scope` depois de reiniciar.

## 7. Fixtures

Requests:

- `play.scope.albums.json` (container fixo, ordem de disco)
- `play.scope.tracks.shuffle.json`
- `queue.shuffle.scope.albums.json` (sorteio por seed)
- `queue.shuffle.scope.artists.json`
- `queue.append.shuffle.json`
- `queue.set.preserva-shuffle.json`

Responses: `play.scope.json`, `queue.shuffle.scope.json`,
`queue.get.scope.json`, `queue.append.json`.

`FakeDaemon`: escolhe item fixo por `kind`, respeita `container`, mantém a fila
para `queue.get` e `queue.unshuffle` e aplica `append` com seed fixa.

## 8. Testes de contrato

- `scope` sem `container` escolhe o mesmo item para a mesma seed.
- `container` inválido ou fora da base responde `not_found`.
- `play` com `scope` e `tracks` vazio não responde `invalid_request`.
- `queue.shuffle` com escopo devolve `scope` e `source` coerentes.
- `queue.get` devolve `scope` depois de `play` com escopo.
- `queue.append` com shuffle não altera a ordem anterior.
- `queue.set` que reordena não zera a seed.
- Engine sem `scope` (v1.23) continua aceitando `play` e `queue.shuffle`.

## 9. Fora desta fatia

- Sorteio ponderado por histórico.
- Escopo paginado com cursor (mix e estação).
- Filtros de escopo além de `downloaded`.
- Fila remota ou colaborativa.
