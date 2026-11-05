# Spec — Origem da fila, tier de qualidade e volume forçado (v1.11)

Data: 2026-11-02. Status: implementado no protocolo; core e engine na branch
`feat/playback-source-quality`.

## 1. Problema

A origem da fila ("tocando de: Álbum X / Busca / Músicas"), o tier de
qualidade do formato negociado (lossy/lossless/hi-res) e o rótulo compacto
(`16-BIT 44.1KHZ`) eram derivados no cliente Windows, hoje arquivado
(`app/src/origin.rs`, `app/src/quality.rs`). O cliente único reimplementaria
a mesma regra em cada alvo. O volume em modo exclusivo não tinha toggle no contrato.

A regra do projeto: comportamento compartilhado por dois ou mais clientes mora
em `talune-protocol`/`talune-core`, nunca no app.

## 2. Decisões

### 2.1 Origem da fila (`source`)

- `QueueSource { kind, title, item_type?, item_id? }` no wire; `kind` é código
  string extenso: `library`, `search`, `album`, `artist`, `playlist`,
  `section`.
- Quem cria a fila declara a origem: o cliente envia `source` no `queue.set` ou
  no `play`. O engine guarda junto da fila.
- `queue.get`, `queue.shuffle`, `queue.unshuffle` ecoam `source`; shuffle e
  unshuffle não mudam a origem (só a ordem).
- `playback.state` e o snapshot de `status` carregam `source` para o cliente
  renderizar a linha de origem sem inferência local.
- `queue.set` sem `source` limpa a origem anterior: cliente antigo (v1.10)
  continua funcionando e o estado volta a "sem origem".
- `item_type`/`item_id` existem para a UI navegar ao clicar na origem; são o
  mesmo par (`type`, `id`) de `CatalogItem`. Sem item (busca, biblioteca,
  seção), só `kind` + `title`.
- A UI mapeia `kind` para ícone e `item_*` para rota; texto fica no cliente.

### 2.2 Tier e rótulo de qualidade

- `quality_tier`: `lossy`, `lossless` ou `hi_res`; ausente quando o tier
  resolvido é vazio.
- Regra (`resolved_tier`/`served_tier` em `talune-player/src/quality.rs`,
  descrita no contrato em
  `2026-11-04-params-and-seq.md`): o código de qualidade servido
  (pós-ladder, entregue pelo Resolver) mapeado por `served_tier` decide;
  sem tier servido, pedido `LOW` → `lossy`; bits válidos acima de 16 ou
  taxa acima de 48 kHz → `hi_res`; demais casos com formato → `lossless`.
  Código de qualidade desconhecido devolve `None` em `served_tier` e não
  levanta o tier.
- `quality_label`: `{bits}-BIT {TAXA}KHZ` em maiúsculas, com bits efetivos
  (`valid_bits` quando maior que zero) e taxa com uma casa decimal sem zeros à
  direita.
- Derivação no core (`talune-player`), publicada no snapshot de `status` e no
  `track.started`. Uma implementação; o cliente único lê nos cinco alvos.
- Limitação registrada: sem código de qualidade servido, o tier não
  distingue codec com perda entregue a 16/44 do FLAC 16/44. A limitação só
  desaparece quando o `Resolver` publica o código servido, que hoje vence.

### 2.3 Volume forçado

- `volume.set { volume, force? }`; `force` default `false`.
- Com `force: true` a saída fica travada em volume efetivo 1.0 em qualquer
  modo: o volume do TALUNE fica indisponível e o controle passa ao volume do
  sistema/dispositivo.
- Com `force: false` o player aplica o volume de software normalmente. Modo
  exclusivo sem `force` segue em 1.0 por bit-perfect.
- O travamento preserva a saída a pleno sinal; não abre mão do bit-perfect.
- `StatusSnapshot.volume_forced` devolve o estado do toggle; `volume` continua
  sendo o volume efetivo.

## 3. Compatibilidade

- Tudo é opcional e aditivo: v1.10 parseia v1.11 ignorando os campos novos.
- Cliente v1.10 mantém inferência local até ler `hello.protocol.minor` 11.
- Nenhuma capability nova: `playback` já cobre fila, estado e volume.

## 4. Fixtures

- Requests: `play.source.json`, `queue.set.source.json`, `volume.set.force.json`.
- Responses: `status.quality.json`, `queue.get.source.json`.
- Events: `playback.state.source.json`, `track.started.quality.json`.
- `FakeDaemon` ecoa `source` em `queue.get`, shuffle, `playback.state` e
  `status`, e responde `volume.set` com `force` + `volume_forced`.

## 5. Fora desta fatia

- Sorteio por escopo em `queue.shuffle` (o pick de um álbum/artista/playlist
  mora hoje no cliente; migra para o core com `source` do item sorteado) —
  registrado como próximo passo.
- `quality.set` em tempo real e tier negociado ao vivo.
- Like/favorito pelo contrato.
