# Spec — Tipos de params, seed do sort=random, seq filtrado e tier resolvido

Data: 2026-11-04. Status: implementado na branch
`feat/TAURI-SVELTE-contract-q12`. Cobre as perguntas Q12 e Q2 e os pontos de
seq e `quality_tier` pendentes da auditoria de contrato. A wire permanece
v1.12: nenhum campo, método ou semântica de wire muda; tudo aqui é tipo Rust,
documentação e prova de fixture.

## 1. Problema

Quatro lacunas de contrato ficaram abertas após a v1.12:

1. Os params de `play`, `seek`, `queue.set`, `volume.set`, `quality.set`,
   `device.select` e `exclusive.set` não tinham tipo Rust: cada consumidor
   parseava `Value` cru e a mesma validação se espalhava por três repos.
2. `search` com `sort: "random"` usa o `id` do request como seed na spec, mas
   o payload não tem `seed` e não se sabia qual seed o engine usava.
3. `event.seq` estava documentado como monotônico "sem semântica de lacuna",
   enquanto o sidecar de áudio só atribui seq ao evento que entrega: evento de
   família filtrada não avança o contador
   (`talune-audio/windows/sidecar/src/session/server.rs`, função `emit`, que
   testa a assinatura antes do `seq += 1`).
4. `quality_tier` documentava só a derivação pelo formato negociado; o core
   hoje resolve o tier pelo código servido (pós-ladder) e usa o formato
   apenas como fallback (`resolved_tier`/`served_tier` em
   `talune-player/src/quality.rs`).

## 2. Tipos de params (Q12)

Todos os structs moram em `payloads`, são aditivos e ignoram campo
desconhecido. Nenhum subiu `PROTOCOL_MINOR`: os campos já existem no wire,
declarados em `docs/methods.md` e no schema; a mudança é de forma, não de
contrato.

| Método | Struct | Campos |
| --- | --- | --- |
| `play` | `PlayParams` | `tracks` (obrigatório), `quality?`, `device?`, `autoplay?`, `exclusive?`, `start_seconds?` (f64), `max_seconds?` (u64), `source?` |
| `seek` | `SeekParams` | `seconds` (f64, obrigatório) |
| `queue.set` | `QueueSetParams` | `tracks` (obrigatório), `index` (usize, obrigatório), `source?` |
| `volume.set` | `VolumeSetParams` | `volume` (f32, obrigatório), `force?` |
| `quality.set` | `QualitySetParams` | `quality` (string, obrigatório; alias `HI_RES` continua válido) |
| `device.select` | `DeviceSelectParams` | `device?` (string ou `null`) |
| `exclusive.set` | `ExclusiveSetParams` | `enabled` (bool, obrigatório) |

Regras:

- `tracks` é `Vec<i64>`, o mesmo tipo do item de `queue.get`.
- `seconds` e `start_seconds` são `f64` porque o player do core usa segundos
  fracionários; `max_seconds` é `u64` por ser teto de duração.
- `volume` é `f32`, igual a `StatusSnapshot.volume`.
- `null` e ausência convergem: `device: null` no fixture parseia como `None`
  e a re-serialização omite o campo. Cliente que envia `null` continua
  válido.
- Os campos opcionais seguem o padrão do crate: `#[serde(default)]` +
  `skip_serializing_if = "Option::is_none"`.

O teste consome os fixtures, não o `FakeDaemon`: um params que não era
aceito quebra o build dos testes, e um params que deixou de ser aceito
quebra o teste.

## 3. Seed do `sort=random` (Q2)

Sem wire novo. Duas opções eram possíveis: `seed` opcional aditiva em
`search` (exigiria minor nova) ou seed paliativo fixo documentado com teste.
Decisão registrada: o paliativo é adotado agora e a `seed` opcional fica
recomendada para a próxima minor.

- Paliativo: sem `seed` no payload, o engine usa `seed = 0`. Com o hash estável
  do core (`SearchRequest.seed`), a mesma consulta na mesma biblioteca
  devolve sempre a mesma ordem, igual ao que o teste do core já valida
  (`SearchSort::Random` duas chamadas seguidas, mesma ordem).
- O pequeno turno já existe no wire: `search` continua sem `seed` e campo
  desconhecido é ignorado. Cliente não deve exigir ordem estável entre
  sessões nem entre bibliotecas diferentes.
- `catalog.home` tem `seed` próprio de string e não muda.

## 4. Tier resolvido (Q4)

Texto do contrato para `quality_tier` em `status` e `track.started`:

- `served_tier(served)` mapeia o código de qualidade servido (pós-ladder,
  entregue pelo Resolver) para `lossy`, `lossless` ou `hi_res`, via
  `Quality::parse` — inclusive o alias `HI_RES` aceito desde a v1.12. Código
  desconhecido devolve `None` e nunca levanta o tier.
- `resolved_tier(served, format, requested)` devolve `served_tier(served)`
  quando existe; sem tier servido, deriva do formato negociado e da
  qualidade pedida: pedido `LOW` → `lossy`; bits válidos acima de 16 ou
  taxa acima de 48 kHz → `hi_res`; formato não vazio → `lossless`; sem
  formato → `quality_tier` ausente.
- O `quality_tier` no snapshot é o `resolved_tier` do core;
  `quality_label` continua derivado só do formato.
- O wire continua com código string (`lossy`/`lossless`/`hi_res`); nenhum
  enum fechado entra.

## 5. Sequência de evento

### 5.1 Regra

`event.seq` é inteiro monotônico por conexão, refletido no `status`.

### 5.2 Evento filtrado não avança a seq

Quando o servidor mantém filtro de famílias por sessão, um evento filtrado é
descartado sem consumir contador: o seq observado pelo cliente continua
contígua. O servidor é a fonte da contagem; cliente não reconta. Reconexão
recomeça em 1 e `status.seq` devolve o último seq entregue.

A redação anterior ("sem semântica de lacuna") deixava em aberto se um
evento filtrado consumia seq; ela passa a dizer explicitamente que não
consome, em `docs/specs/wire-format.md`.

## 6. Compatibilidade

- Wire v1.12 intacto: nenhum campo, método ou capability novo; nenhum
  fixture de request/response/event novo.
- O schema não muda: os params descritos já são admitidos hoje.
- Cliente v1.10–v1.12 não é afetado.

## 7. Testes

### 7.1 Round-trip de params

`tests/params_roundtrip.rs`: um teste por método. Lê o fixture de request,
transforma `params` no struct do contrato, re-serializa e re-parseia e
compara os structs, além de validar os valores esperados do fixture.

### 7.3 Seed ignorada

`search` com `seed: 42` extra parseia e sai sem o campo na re-serialização.

### 7.5 Tier com fixture

Leitura direta dos três fixtures da §4: `hi_res` em exclusivo 96 kHz/24
bits, `lossless` no 16/44 do snapshot e `quality_tier` ausente sem
qualidade servida. Os valores são comparados contra os códigos do módulo
`quality_tiers`, não contra strings cruas.

## 8. Decisões

1. Sem bump de minor: a v1.12 já falava tudo isto como schema; a mudança é
   de forma. `seed` de `search` entra, se for aprovada, na minor 13.
2. `seconds` e `start_seconds` ficam `f64`; `max_seconds` fica `u64`.
3. `quality_tier` descreve a regra do core (servido ganha, formato como
   fallback); o wire continua com código string.

## 9. Fora desta fatia

- `seed` de `search` no wire (decisão do dono; minor 13).
- Cobertura numérica do schema mantida como está (admite número e string).
