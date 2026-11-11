# Spec — Sorteio por escopo em `queue.shuffle`

Data: 2026-11-02. Status: **revisada em 2026-11-11.** O contrato vigente é
[`2026-11-11-v1-24-shuffle-por-contexto.md`](2026-11-11-v1-24-shuffle-por-contexto.md):
o conteúdo do contêiner sorteado passa a ser embaralhado, o teto de 100 cai,
`play` ganha `scope` e entra `queue.append`. O texto abaixo fica como histórico
da primeira proposta. Protocolo alvo original: v1.12 (aditivo). Crate `0.10.0` quando entrar. O wire vigente continua o da
v1.11; esta spec só desenha o contrato.

## 1. Problema

Hoje a UI escolhe o item sorteado. Ela lê a listagem da biblioteca, sorteia um
álbum, artista ou playlist, monta a fila e só então chama `queue.shuffle`. A
mesma regra existe em cada cliente e diverge: teto de faixas, ordem do álbum e
ponto de partida do artista saem diferentes.

O core já tem a listagem da biblioteca e o catálogo. O sorteio pertence a ele.

## 2. Comportamento de referência

O produto que serve de modelo faz o seguinte, e é o que esta spec adota:

- A seed é de 32 bits e o embaralhamento roda sobre uma cópia da lista. A
  mesma seed reproduz a mesma ordem.
- Ao ligar o sorteio, a faixa atual é o pivô e não se move: ela fica em
  primeiro e a reprodução continua.
- Álbum sorteado toca **sempre na ordem original**. Sorteio escolhe o álbum,
  não a ordem das faixas dele.
- Artista sorteado escolhe um ponto de partida dentro da lista de faixas; a
  ordem da lista continua a original.
- As abas da biblioteca sorteiam **uma entidade** e montam a fila a partir
  dela: Álbuns escolhe um álbum, Perfis um artista, Playlists uma playlist.
- Listas de faixas e favoritos param em 100 itens.
- O sorteio de servidor ancora no item atual mesmo sem seed. Se o core imitar
  isso, a âncora precisa ser explícita no contrato, nunca implícita.
- Seed e pivô precisam sobreviver com a fila e voltar no snapshot.
- Origem paginada, como mix ou estação, precisaria de cursor de continuação
  opcional; fica para depois.

## 3. Contrato

`queue.shuffle` ganha um campo opcional:

```
queue.shuffle
  params: {
    seed?: u32,
    pivot?: i64,
    scope?: {
      kind: "tracks" | "favorites" | "albums" | "artists" | "playlists",
      seed?: u32
    }
  }
  result: {
    tracks: [i64],
    index: usize,
    seed: u32,
    shuffled: true,
    source?: QueueSource
  }
```

- Sem `scope`, o método é exatamente o da v1.10/v1.11: ordena a fila atual,
  pivot em primeiro, `seed` gerada quando ausente.
- Com `scope`, o engine resolve o item sorteado, monta a fila e devolve
  `source` com a origem do item (`kind`, `title`, `item_type`, `item_id`), no
  formato que a v1.11 já publica. O cliente não manda `tracks`.
- `seed` no topo continua sendo a seed da ordem. `scope.seed` é a seed do
  sorteio do item; ausente, o engine usa a mesma `seed` da ordem, como no
  produto de referência. Para reproduzir a mesma escolha, o cliente reenvia os
  dois valores; o item sorteado volta também em `source.item_id`.
- `pivot` é o mesmo da v1.10 e vale nos dois modos. Com escopo, se a faixa
  atual pertence à fila nova, ela vai ao índice 0; se não pertence, o índice é
  o do escopo (0 ou o inicial sorteado) e o áudio não começa sozinho.
- `queue.get` continua devolvendo `tracks`, `index`, `seed`, `shuffled` e
  `source`; a fila montada por escopo aparece como qualquer outra.
- `queue.unshuffle` restaura a ordem original guardada, inclusive quando a
  fila nasceu de um escopo.
- Os códigos de `scope.kind` são string extensível, como o resto do wire;
  `kind` desconhecido responde `invalid_request`.

Cada escopo tem uma regra de fila:

| `kind` | Item sorteado | Fila |
| --- | --- | --- |
| `tracks` | nenhum | faixas da biblioteca, embaralhadas, teto 100 |
| `favorites` | nenhum | favoritos, embaralhados, teto 100 |
| `albums` | um álbum da listagem | faixas do álbum em ordem original |
| `artists` | um artista da listagem | faixas do artista em ordem original, índice inicial sorteado |
| `playlists` | uma playlist salva | faixas da playlist embaralhadas |

`source` acompanha o escopo: `library` para faixas e favoritos, `album`,
`artist` e `playlist` com `item_type`/`item_id` do item sorteado.

## 4. Compatibilidade

- Campo opcional: engine v1.11 ignora `scope` e embaralha a fila atual, o que
  seria errado. Por isso o cliente só envia `scope` com
  `hello.protocol.minor` pelo menos 12; abaixo disso mantém a escolha local.
- Nenhuma capability nova; `playback` cobre fila e estado.
- `queue.get` e `queue.unshuffle` não mudam de assinatura.

## 5. Persistência

Seed, pivô e escopo precisam ir junto da fila salva, conforme a pendência de
persistência já registrada no core. Sem isso, reiniciar o engine perde o item
sorteado e a ordem original, e `queue.unshuffle` não tem para onde voltar.

## 6. Fixtures

- Requests: `queue.shuffle.scope.albums.json`, `queue.shuffle.scope.artists.json`
  e `queue.shuffle.scope.tracks.json`.
- Responses: `queue.shuffle.scope.json` com `source` e `seed`, e
  `queue.get.scope.json`.
- `FakeDaemon` resolve um item fixo por `kind`, devolve `source` e mantém a
  fila para `queue.get` e `queue.unshuffle`.

## 7. Fora desta fatia

- Cursor de continuação para escopo paginado (mix e estação).
- Filtros no escopo (baixado, qualidade, selo) além do que a biblioteca já
  suporta.
- Sorteio ponderado ou por histórico; a ordem continua sendo Fisher-Yates com
  seed.
- Escolha do item na UI; com o contrato entregue, o cliente para de sortear.
