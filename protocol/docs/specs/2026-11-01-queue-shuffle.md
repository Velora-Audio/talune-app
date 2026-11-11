# Spec: shuffle e unshuffle da fila

Data: 2026-11-01. Protocolo alvo: v1.10 (aditivo). Crate: `0.8.0`.

## 1. Objetivo

Mover o shuffle da UI para o contrato, o core e o engine. A UI deixa de
duplicar seed, Fisher-Yates e pivot; passa a pedir `queue.shuffle` e
`queue.unshuffle` e a ler `queue.get`.

A ordem é determinística: a mesma seed, a mesma fila e o mesmo pivot produzem
a mesma ordem. O shuffle nunca altera o conjunto de faixas, só a ordem.

## 2. Contrato

Dois métodos novos, aditivos:

```
queue.shuffle
  params: { seed?: u32, pivot?: i64 }
  result: { tracks: [i64], index: usize, seed: u32, shuffled: true }

queue.unshuffle
  params: {}
  result: { tracks: [i64], index: usize, seed: null, shuffled: false }
```

- `seed` ausente: o engine gera um u32 e devolve em `result.seed`.
- `pivot` ausente: a faixa atual do player. Sem faixa atual, a primeira faixa
  da fila, índice 0.
- O pivot fica em primeiro e o índice devolvido é 0 nos dois métodos.
- `queue.unshuffle` devolve a ordem original e o índice da faixa atual nela
  (a próxima a tocar é a seguinte na ordem; a atual não é cancelada).
  Só quando a faixa atual não está na ordem original é que o índice é 0.
- Fila vazia não é erro: `tracks: []`, `index: 0`, `seed` gerado ou informado,
  `shuffled: true`. `queue.unshuffle` devolve `tracks: []`, `seed: null`.
- `queue.get` continua com `tracks` e `index`. `seed` e `shuffled` entram como
  campos opcionais no snapshot; cliente v1.9 ignora os dois.
- `queue.set` e `queue.get` não mudam de assinatura nem de semântica.

Payloads no módulo `payloads`: `QueueShuffleParams`, `QueueSnapshot`,
`QueueShuffleResult` e `QueueUnshuffleResult`.

## 3. Decisões

1. **Seed gerada no engine.** A UI pode pedir uma seed específica para
   reproduzir a ordem; sem seed, o engine usa `rand::random::<u32>()` e a
   devolve. A UI não gera mais seed por conta própria.
2. **Pivot desconhecido cai no índice 0.** Se `pivot` não pertence à fila, o
   engine usa a primeira faixa da fila original. Não é erro; a ordem devolvida
   continua válida e determinística.
3. **Shuffle sempre parte da fila original.** O daemon guarda a fila anterior
   ao primeiro shuffle. Chamar `queue.shuffle` de novo com a mesma seed, a
   mesma fila e o mesmo pivot devolve a mesma ordem. Sem isso, embaralhar a
   fila já embaralhada quebraria a idempotência.
4. **Fila vazia não falha.** O método devolve a estrutura do contrato com
   lista vazia. O engine não chama `set_queue` nesse caso, para não parar uma
   reprodução em curso.
5. **`queue.get` devolve `seed` e `shuffled` quando conhecidos.** `shuffled` é
   `false` e `seed` fica ausente ou `null` quando a fila não está embaralhada.
   Os dois são opcionais no schema para aceitar engine v1.9 e fixtures antigas.

6. **A UI não gera ordem local.** Depois da v1.10, o botão de aleatório chama
   `queue.shuffle`, desligar chama `queue.unshuffle` e o estado vem de
   `queue.get`. O app escolhe o escopo (aba, álbum, artista, playlist) e monta
   a fila; escopo não vai no wire.

## 4. Comportamento no player

O engine chama `Player::set_queue` com a ordem calculada e índice 0. O player
compartilhado não expõe um método que troque a fila sem tocar na faixa atual.
O comportamento observável é:

- pivot igual à faixa atual e player tocando ou pausado: a fila muda e a faixa
  atual continua, sem reiniciar;
- pivot diferente da faixa atual e player tocando ou pausado: `set_queue`
  reinicia na faixa do pivot, posição 0;
- player em `Stopped`: `set_queue` só ajusta a fila e o índice, sem iniciar
  áudio;
- fila vazia: nenhuma chamada a `set_queue`.

Nenhum caminho chama `play`: o engine não inicia reprodução sozinho, mas
`set_queue` pode trocar a faixa corrente quando o pivot pedido não é a faixa
atual. A UI que quiser preservar a faixa em reprodução deve omitir `pivot` ou
mandar a faixa atual.

Cada `set_queue` emite `queue.changed` pelo player com `length` e `index`.
Nenhum evento novo é necessário.

## 5. Core

`talune-playback` expõe `queue::shuffle_tracks(tracks, seed, pivot) -> Vec<i64>`.
A função reutiliza o mesmo `StdRng` seedado e o mesmo Fisher-Yates de
`Queue::shuffle`: pivot em primeiro, restante embaralhado, nenhuma faixa
repetida ou perdida. `Queue::shuffle` passa a usar a mesma rotina interna.

## 6. Engine

- O daemon mantém `original` (fila antes do shuffle), `seed` e `shuffled`.
- `queue.set` e `play` resetam o estado de shuffle; a fila informada vira a
  fila original.
- `queue.shuffle` calcula a ordem a partir da original, chama `set_queue` com
  índice 0 e guarda seed e ordem.
- `queue.unshuffle` restaura a original, chama `set_queue` com o índice da
  faixa atual e limpa seed. `set_queue` com a mesma faixa não reinicia
  a reprodução, só reposiciona a fila.
- `queue.get` lê a ordem atual do player e acrescenta `seed` e `shuffled`.

## 7. Testes

- Protocolo: fixtures de request e response, schema, roundtrip, estabilidade
  de métodos e versão, e snapshot antigo sem `seed`/`shuffled`.
- Core: mesma seed, pivot em primeiro, seed 0, faixa única, lista vazia,
  unshuffle e nenhuma faixa perdida.
- Engine: seed informada, seed gerada, pivot explícito, pivot desconhecido,
  unshuffle, fila vazia e idempotência.

## 8. Limitações

- `set_queue` pode reiniciar a faixa do pivot quando ele difere da faixa
  atual; o contrato não tem um método de reordenar sem tocar no áudio.
- O estado de shuffle vive no daemon. Reiniciar o engine perde a fila
  original, a seed e a ordem; `queue.get` volta vazio.
- O player compartilhado mantém o shuffle da cauda por conta própria; este
  contrato cobre a fila inteira, não a cauda do autoplay por rádio.
