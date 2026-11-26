# Spec — Wire v1.13 mínima para a barra do player

Data: 2026-11-05. Status: proposta. Nada desta spec está implementado.
Wire atual: 1.12 (`PROTOCOL_MINOR` = 12, `talune-protocol/src/lib.rs:6`).
Crate do protocolo: `0.10.0`. Tag `v1.13.0` só o dono cria, e só depois das
aceitações da seção 7.

Esta spec cobre o menor conjunto upstream que deixa o cliente desenhar a barra
sem regra de negócio no shell. A consolidação
`talune-client/docs/specs/2026-11-05-player-fronteira-consolidada.md` adiou
`TrackDetail` para uma v1.14. Este brief puxa o mínimo tipado para a v1.13:
sem isso o shell receberia o JSON cru do provedor, e a regra de camada proíbe
isso. Letra, favorito, escopo de shuffle, settings, mute e campos novos de
volume continuam fora.

Premissas, válidas até o dono corrigir:

1. Aprovar esta spec aceita, dentro da minor, as três mudanças de semântica
   marcadas na seção 7 (`previous`, aperto do resultado de `track`, valor de
   `bit_perfect`). Sem esse aceite, ADR 0003 trata mudança de semântica como
   major. Não há plano de major nesta fatia.
2. Campo novo é opcional. Fixture 1.12 continua válida. Engine antigo responde
   `unsupported_method` em `repeat.set`.
3. Código de repeat no fio é `Off`, `All`, `One`
   (`talune-protocol/src/lib.rs:425-429`). O fixture `status.json` traz
   `"repeat": "off"` e não descreve o que o engine emite
   (`talune-player/src/player.rs:42-47,1922`).
4. `talune-audio` não fala a wire e não depende do protocolo. O objeto `output`
   é preenchido pelo core a partir da porta de áudio.
5. Nenhum segredo, token ou URL assinada entra em fixture, evento ou DTO.
6. ADR 0005 (aceito em 2026-11-05) vale. R1 a R8 bloqueiam PR. A UI não
   decide, não infere campo e não persiste repeat nem volume enquanto o
   core não guarda. Na dúvida, a regra fica no Rust.

## 1. Objetivo e critério de sucesso

O cliente único, nos cinco alvos, desenha a barra lendo o contrato. O shell
entrega DTO. Não decide repeat, previous, duração nem selo.

Sucesso, verificável:

1. Ciclo de repeat chama `repeat.set` e lê `status.repeat` igual a `Off`,
   `All` ou `One`. Engine 1.12 responde `unsupported_method`; o botão nasce
   desabilitado, com tooltip honesto, sem ciclo local.
2. A barra mostra título, artista, álbum, duração e capa a partir de
   `TrackDetail` e de `image_id`. A capa sai de `ImageTemplate.url_for`. Id
   vazio ou com `://` não vira URL (`talune-protocol/src/lib.rs:1091-1101`).
   O WebView não recebe o objeto cru do provedor.
3. `bit_perfect` é verdadeiro só com modo exclusivo e formato negociado igual
   ao decodificado (taxa, canais, `bits`, `valid_bits`). Modo exclusivo sozinho
   não basta. O core publica `converted` quando os dois formatos são conhecidos.
   A UI não compara formato para decidir o selo (ADR 0005, R2). Sem `output`,
   não afirma formato de saída.
4. `previous` com posição maior que 3000 ms reinicia a faixa no core. Com
   posição menor ou igual, volta uma faixa. O shell não mede os 3 s.
5. `duration_ms = 0` é duração desconhecida, e a barra fica indeterminada.
   No fim natural da fila, `status` guarda a posição final, não `(0, 0)`.
   Durante `buffering: true` não sai evento `position`.
6. Uma sessão longa entrega `playback.state`, `position`, `track.started` e
   `track.ended` sem abrir um pipe por comando. O shell não interpreta a regra
   desses eventos; só traduz payload já tipado em DTO.

## 2. Escopo e fora de escopo

Entra:

| # | Item | Onde a regra mora |
| --- | --- | --- |
| 1 | `repeat.set`, eco em `status.repeat` e `playback.state` | protocolo + core |
| 2 | `TrackDetail` no resultado de `track`; metadados opcionais em `track.started` | protocolo + core |
| 3 | Selo honesto: `bit_perfect`, `format` = fonte, objeto `output`, `fallback` estruturado | áudio calcula; core publica |
| 4 | Regra de 3 s do `previous` | core |
| 5 | `duration_ms = 0` = desconhecido; posição final no fim da fila; `position` cala no buffering | core; doc do protocolo |
| 6 | Entrega contínua dos eventos já existentes | composition root + shell; pipe já sabe falar sessão |

Fora, com motivo. Nenhum é pré-requisito oculto dos seis itens:

| Adiado | Motivo | Por que não bloqueia a barra |
| --- | --- | --- |
| `favorite.set` | Três formas incomparáveis na consolidação; não há método no fio (`lib.rs:304-344`) | O botão de curtir permanece desabilitado. Transporte, fila e selo não leem favorito |
| `LyricsResult` | Resultado cru, schema aberto (`message.schema.json:2572-2575`). Exige a mesma janela de compat do `track`, e a barra mínima não renderiza letra | A barra não chama `lyrics` |
| `queue.shuffle` com `scope` | Spec pronta e sem implementação. A v1.12 já saiu sem esse campo | `queue.shuffle` sem `scope` já embaralha a fila atual |
| `settings.get` / `settings.set` de reprodução | O despacho responde `unsupported_method` (`talune-engine-dispatch/src/lib.rs:326-329`) | Repeat e volume da sessão vivem no player. Disco não é necessário para desenhar o controle |
| `muted` no fio | Não existe em `VolumeSetParams` nem no snapshot (`lib.rs:1310-1314,1375-1409`) | `volume.set` e `status.volume` já movem o slider. Mute entre processos é outra decisão |
| Campos novos de volume (`volume_preferred`, `volume_locked`, `volume_lock_reason`) | O slider lê `volume` e `volume_forced`, que já existem | A trava de exclusivo continua interna. Explicar a trava é polish, não bloqueio |

Persistência de repeat em disco também fica fora. Ver seção 3.1. Não é
pré-requisito: o botão funciona enquanto o processo vive.

`talune-design` não muda. Não há token novo.

## 3. Contrato proposto

Regra transversal, já do protocolo: minor só adiciona campo opcional, método ou
capability (`talune-protocol/docs/versioning.md:14-15`). Campo desconhecido é
ignorado. Valor desconhecido em comando de estado responde `invalid_request` e
não altera estado. Método ausente em engine antigo responde `unsupported_method`.
Código extensível é string. Enum fechado não entra no fio. Cliente só envia
`repeat.set` e só exige campo novo quando `hello.protocol.minor` >= 13.

`repeat.set` é idempotente: o mesmo `mode` duas vezes devolve sucesso e não
cria efeito extra além do eco. Não há chave de idempotência; a operação é
atribuição de estado, e repetir o mesmo corpo é seguro. Corpo diferente é outro
pedido, não um retry.

### 3.1 `repeat.set`

| | |
| --- | --- |
| Nome | `repeat.set` |
| Params | `{ "mode": "Off" \| "All" \| "One" }` |
| Resultado | `{}` |
| Versão | wire 1.13, aditivo |
| Compatibilidade | Método novo. Engine 1.12: `unsupported_method`. Campo `mode` desconhecido, ausente ou de outro tipo: `invalid_request`, repeat anterior intacto |
| Fixture a criar | `fixtures/requests/repeat.set.json`; `fixtures/responses/repeat.set.json`; `fixtures/responses/repeat.set.invalid.json` |

Códigos iguais a `repeat_modes`. Campo `mode`, não `repeat`: o snapshot já usa
`repeat` para o estado, e o comando nomeia o que muda, no mesmo espírito de
`exclusive.set` / `quality.set`. Minúsculo (`off`) é inválido. Não criar um
segundo vocabulário.

Eco:

- `status.repeat` já existe e já publica `Off` / `All` / `One`. Continua
  obrigatório no snapshot. Não muda de tipo.
- `playback.state` ganha `repeat` opcional. Engine 1.13 inclui o código em
  todo `playback.state`. Ausente significa engine antigo ou desconhecido. O
  cliente não rejeita código desconhecido: desenha ícone neutro e não o devolve
  em `repeat.set`.
- `Command::SetRepeat` hoje não publica nem emite
  (`talune-player/src/player.rs:569-572`). A implementação emite
  `playback.state` e atualiza o snapshot no mesmo turno, mesmo se o modo não
  mudou.

Persistência nesta minor: só memória do player. `status.repeat` é a leitura.
Restart volta ao default `Off`. O cliente não grava repeat em disco, em
`localStorage` nem em estado de UI que sobreviva ao processo: isso faria a UI
de fonte de verdade (ADR 0005, R3). A tabela `queue_state` guarda um JSON
opaco (`talune-library/src/lib.rs:55-59`) e o código da biblioteca não grava
`repeat`. A spec de fila
(`talune-core/docs/specs/2026-11-01-queue-persistence.md`) pede `off|all|one`
minúsculo. Quando essa persistência for implementada, grava o código do fio
(`Off` / `All` / `One`), não um terceiro vocabulário. Isso não entra nesta
minor.

`One` com `next` manual está na seção 7. `repeat.set` não depende dessa
resposta. O ramo de `next` sim.

Exemplo, sem segredo:

```json
{
  "type": "request",
  "id": 4,
  "method": "repeat.set",
  "params": { "mode": "All" }
}
```

```json
{
  "type": "response",
  "id": 4,
  "method": "repeat.set",
  "result": {}
}
```

```json
{
  "type": "event",
  "seq": 8,
  "method": "playback.state",
  "params": {
    "status": "Playing",
    "position_ms": 42000,
    "duration_ms": 215000,
    "repeat": "All"
  }
}
```

O fixture `fixtures/responses/status.json` continua válido (schema não enumera
`repeat`). No mesmo PR do protocolo, o valor de exemplo passa de `"off"` para
`"Off"`, para o exemplo bater com o engine. Isso não é quebra de schema.

### 3.2 `track` → `TrackDetail`

| | |
| --- | --- |
| Nome | `track` (método existente) |
| Params | `{ "id": i64 }` — inalterado (`fixtures/requests/track.json`) |
| Resultado | `TrackDetail` |
| Versão | wire 1.13 |
| Compatibilidade | Campos novos opcionais. `additionalProperties` permanece `true`, então `fixtures/responses/track.json` (`id` + `title`) continua válido. Engine 1.13 não reemite chave desconhecida do provedor. Isso aperta o conteúdo de um método existente: aceite na seção 7. Cliente 1.12 que só lia `id` e `title` segue. Cliente que dependia de chave não publicada quebra — o contrato publicado não listava essas chaves |
| Fixture a criar | `fixtures/responses/track.detail.json`. Não apagar `fixtures/responses/track.json` |

Campos. Só o que a barra pinta. Sem faixa, disco, favorito, qualidade nem letra.

| Campo | Tipo | Obrigatório | Regra |
| --- | --- | --- | --- |
| `id` | integer | não no schema; engine envia quando conhece | Igual ao fixture 1.12. Não virar string |
| `title` | string | não no schema; engine envia quando o provedor tem título | Igual ao fixture 1.12 |
| `artist` | string | não | Nomes para exibição. Ausente = desconhecido. Não usar `subtitle` de `CatalogItem` como nome de campo no fio: `subtitle` no catálogo é artista, e a barra precisa do nome explícito |
| `album` | string | não | Título do álbum, não o id. Ausente = desconhecido |
| `image_id` | string | não | Id opaco. Nunca URL. Vazio não é enviado. Valor com `://` é descartado na normalização, não repassado |
| `duration_ms` | integer ≥ 0 | não | Milissegundos. Desconhecida: campo omitido. Não usar `0` aqui; `0` fica reservado ao ponteiro de playback |
| `images` | `ImageTemplate` | não | Só neste resultado, não em evento quente. `url` é molde com `{id}` e `{size}`, o mesmo molde que o catálogo já publica. Sem query assinada |

Normalização no core, nunca no cliente e nunca no áudio. O despacho hoje
devolve `Value` cru (`talune-engine-dispatch/src/lib.rs:271-278`;
`talune-api/src/v1.rs:424-430`). O normalizador reusa o caminho `TRACK` de
`item_from_v1` (`talune-api/src/catalog.rs:1222-1246`) e lê o título do álbum
do mesmo objeto, porque `CatalogItem` não carrega esse título. Chave que não
está na tabela acima é descartada antes do fio. URL assinada não atravessa.

O player não tem metadado: `Resolver` só abre áudio
(`talune-player/src/resolver.rs:10-32`). Para preencher `track.started` sem
ida e volta do WebView, o core ganha uma porta opcional de metadado, injetada
pelo composition root. A porta devolve `TrackDetail` já normalizado ou nada.
Cache por `track_id` fica nessa implementação, não no fio. Porta ausente:
evento sem metadado, e a barra pode chamar `track` uma vez. O shell não chama
o provedor e não vê o `Value` cru.

Exemplo:

```json
{
  "type": "response",
  "id": 1,
  "method": "track",
  "result": {
    "id": 1,
    "title": "Faixa",
    "artist": "Artista",
    "album": "Álbum",
    "image_id": "aa-bb-cc",
    "duration_ms": 215000,
    "images": {
      "url": "https://images.example/images/{id}/{size}x{size}.jpg",
      "sizes": [80, 160, 320, 640]
    }
  }
}
```

### 3.3 `track.started` — metadados opcionais

| | |
| --- | --- |
| Nome | `track.started` (evento existente) |
| Params | payload atual mais os opcionais abaixo |
| Resultado | evento, não response |
| Versão | wire 1.13, aditivo |
| Compatibilidade | Cliente 1.12 ignora campo novo. Fixture `fixtures/events/track.started.json` continua válido |
| Fixture a criar | `fixtures/events/track.started.meta.json` |

Campos novos, todos opcionais, omitidos quando desconhecidos: `title`,
`artist`, `album`, `image_id`. Sem `images` no evento: o molde já veio em
`track` ou numa página de catálogo, e repetir o molde a cada faixa só infla.
Sem URL.

O formato achatado (`sample_rate`, `channels`, `bits`, `valid_bits`) continua
sendo a fonte decodificada. Ver 3.4.

```json
{
  "type": "event",
  "seq": 2,
  "method": "track.started",
  "params": {
    "track_id": 1,
    "index": 0,
    "sample_rate": 44100,
    "channels": 2,
    "bits": 16,
    "valid_bits": 16,
    "bit_perfect": false,
    "device": "Saída",
    "mode": "shared",
    "title": "Faixa",
    "artist": "Artista",
    "album": "Álbum",
    "image_id": "aa-bb-cc"
  }
}
```

### 3.4 Selo: fonte, `output`, `fallback`, `bit_perfect`

Fato no código: `format` do snapshot e de `track.started` é o fluxo
decodificado, não o formato do device. WASAPI guarda `format: source` e
`format()` devolve esse valor (`talune-audio/windows/sidecar/src/win.rs:197,365-368`).
Shared abre com `autoconvert: true` (`win.rs:669-677`). Não renomear os campos
achatados: renomear é major. Documentar que eles são a fonte.

| | |
| --- | --- |
| Nome | campos opcionais em `status` e em `track.started` |
| Params | — |
| Resultado / payload | `output?`, `fallback?` |
| Versão | wire 1.13, aditivo |
| Compatibilidade | Ausência = desconhecido, não "igual à fonte". Fixtures 1.12 de `status` e `track.started` seguem válidos. `bit_perfect` não muda de tipo; muda o valor (seção 7) |
| Fixture a criar | `fixtures/responses/status.output.json`; `fixtures/events/track.started.output.json` |

`converted` opcional, boolean, no snapshot e em `track.started`. O core calcula.
A UI não compara os quatro campos (ADR 0005, R2: dado derivado chega tipado).

| Valor | Quando |
| --- | --- |
| ausente | `output` ausente, ou um dos lados sem formato |
| `false` | os quatro campos da fonte e de `output` são iguais |
| `true` | algum dos quatro difere |

Não é o selo. `bit_perfect` continua a invariante 6. `converted: true` com
`bit_perfect: false` é o caso shared que reamostrou. A UI mapeia os dois
códigos para texto e não combina volume nem tier para produzir outro bool.

`output`, só o formato negociado. Sem repetir `mode`, `device` ou
`bit_perfect`: já estão no pai.

| Campo | Tipo | Regra |
| --- | --- | --- |
| `sample_rate` | integer ≥ 0 | Taxa negociada com o device |
| `channels` | integer ≥ 0 | Canais negociados |
| `bits` | integer ≥ 0 | Container negociado |
| `valid_bits` | integer ≥ 0 | Bits válidos negociados |

Ausente quando a saída não está aberta, ou quando o formato negociado não é
observável. A UI mostra a fonte e não escreve "saída". Não inventar formato.
Não há `kind` extra: `bit_perfect` e `converted` já são o derivado. Comparar
formato na UI para escolher o selo viola R2.

`fallback`, no snapshot e em `track.started`, quando a abertura pedida caiu:

| Campo | Tipo | Regra |
| --- | --- | --- |
| `requested_mode` | string | `exclusive` ou `shared` |
| `mode` | string | Modo que ficou |
| `code` | string | Código já existente: `device_busy`, `format_unsupported`, `device_not_found` |

Sem `message` neste objeto. O evento `output.fallback` já carrega `message`
(`fixtures/events/output.fallback.json`) e continua igual, para não quebrar
leitor 1.12. O snapshot hoje guarda a mensagem solta em `fallback_reason`
(`talune-player/src/player.rs:1606-1608`), apesar do nome. Não reescrever esse
campo nesta minor: quem já exibe a string veria um código no lugar da frase.
Cliente 1.13 lê `fallback.code` e não exibe `fallback_reason`.

`bit_perfect` no fio significa a invariante 6 de `talune-audio/AGENTS.md`:
verdadeiro só quando o modo é exclusivo e o formato negociado é igual ao
decodificado, campo a campo (`sample_rate`, `channels`, `bits`, `valid_bits`).
Shared é sempre falso, mesmo com formatos iguais. Volume do app e tier lossy
não entram neste bool. A UI só mapeia `bit_perfect`, `converted`,
`quality_tier` e `volume` para texto (i18n). Não produz um terceiro bool.
Ganho do device não é verificado; o tooltip diz isso. Não há campo novo para
o ganho.

WASAPI hoje devolve `mode == Exclusive` (`win.rs:374-376`). CoreAudio usa
`holds`, que aceita container mais largo (`apple/apple-audio/src/format.rs:37-39`).
Os dois passam a usar igualdade. O teste que trata 16 bits em container de 24
como bit-perfect deixa de valer.

A porta `Output` do áudio e a porta irmã do player ganham
`negotiated_format() -> Option<AudioFormat>`, com default `None`. Default
evita quebra de implementador. `None` obriga `bit_perfect` falso e omite
`output`. Não usar `format()` como fallback do negociado: `format()` é a fonte,
e o fallback mentiria.

Exemplo de snapshot parcial:

```json
{
  "sample_rate": 96000,
  "channels": 2,
  "bits": 24,
  "valid_bits": 24,
  "bit_perfect": false,
  "mode": "shared",
  "output": {
    "sample_rate": 48000,
    "channels": 2,
    "bits": 24,
    "valid_bits": 24
  },
  "converted": true,
  "fallback": {
    "requested_mode": "exclusive",
    "mode": "shared",
    "code": "format_unsupported"
  }
}
```

Não entram: `codec`, `bitrate_kbps`, `quality_requested`, volume do device,
evento `output.changed`. `converted` entra, calculado no core. O evento
`output.fallback` já cobre a queda. O selo seguinte vem em `track.started` ou
num `status`.

### 3.5 `previous` — regra de 3 s

| | |
| --- | --- |
| Nome | `previous` (método existente) |
| Params | nenhum |
| Resultado | `{}` |
| Versão | sem campo novo. Muda o efeito. Aceite na seção 7 |
| Compatibilidade | Cliente 1.12 falando com engine 1.13 recebe a regra nova. Não há flag. Rollback é reverter o commit do core, não um campo |
| Fixture a criar | nenhum de request. Teste de player, não fixture de fio. `fixtures/responses/previous.json` permanece `{}` |

Regra, no core (`talune-player/src/player.rs:1404-1414` hoje sempre volta, ou
reinicia se já é a primeira):

1. Sem faixa corrente e sem posição retida: no-op.
2. Se `position_ms > 3000`: `seek(0)` na mesma faixa. Não emite `track.ended`.
   Emite `position` e `playback.state`.
3. Se `position_ms <= 3000` e o índice é maior que 0: faixa anterior, do início.
   `track.ended.completed = false`.
4. Se `position_ms <= 3000` e já é a primeira: `seek(0)`, como hoje.
5. Vale em `Playing` e em `Paused`. Usa a posição do snapshot, não um relógio
   da UI. Duração desconhecida não muda a comparação.
6. A constante 3000 ms mora no player. Não vai para o fio e não mora no cliente.

`methods.md:47-49` hoje diz que `previous` volta uma faixa. O PR do protocolo
atualiza essa frase. O método, os params e o resultado não mudam.

### 3.6 Duração 0, fim de fila, `position` no buffering

Sem campo novo. Três correções de comportamento. A doc publicada e o código
divergem no buffering; a doc vence.

| Tema | Hoje | Contrato 1.13 |
| --- | --- | --- |
| Duração desconhecida | `total_frames = None` copia a posição para a duração (`player.rs:1891-1894`). A barra vai a 100% | `duration_ms = 0`. Posição continua avançando. UI indeterminada |
| Faixa sem amostra | `total_frames = Some(0)` já falha com `decode_failed` (`player.rs:761-763`) | Igual. Por isso `0` está livre para "desconhecida" |
| Fim natural da fila | `segments.clear()` e `position()` sem segmento devolve `(0, 0)` (`player.rs:1214-1222,1881-1898`) | `Stopped` guarda a última posição ouvida e a duração conhecida. Não publica `(0, 0)` |
| Troca manual | `track.ended.completed = false` (`player.rs:1424`) | Igual. A faixa nova começa em 0. Não reter posição da faixa anterior |
| `position` no buffering | Doc: não emite se há buffering (`docs/methods.md:216-220`). Código emite em todo `Playing` (`player.rs:1870-1874`) | Código segue a doc. Não emite `position` enquanto `buffering = Some(true)`. Emite um `position` quando o buffering cai, mais o `playback.state` que já existe. Pausa e `Stopped` continuam sem `position` |
| Depois de `play`, `resume`, `seek` | Doc pede um `position` imediato | Continua, se não estiver em buffering |

`duration_ms = 0` no ponteiro (`position`, `playback.state`, `status`) significa
desconhecida. Não significa faixa de comprimento zero. Cliente 1.12 que tratava
`0` como "vazio" pode mostrar indeterminado num caso que antes vinha errado
(duração igual à posição). É correção, não campo novo.

Fixture: `fixtures/events/position.json` pode ganhar um irmão
`fixtures/events/position.unknown.json` com `duration_ms: 0` e `position_ms`
maior que 0, para o schema aceitar o caso. O fixture antigo permanece.

## 4. Mudanças por repositório

Ordem: protocolo, core, áudio, design, cliente. Áudio não espera o protocolo:
não fala a wire. O adapter no cliente espera os dois.

| Módulo | Responsabilidade | Depende de |
| --- | --- | --- |
| `repeat-set` | método, eco, fixture | protocolo, depois core |
| `track-detail` | resultado tipado e metadado no evento | protocolo, depois normalizador no core |
| `output-seal` | igualdade de formato e objeto `output` | áudio e core em paralelo; cliente por último |
| `pointer-rules` | 3 s, duração 0, fim de fila, buffering | core. O ramo de `previous` espera o aceite da seção 7 |
| `event-pump` | sessão longa e DTO | pipe já existe; shell e composition root |

### 4.1 `talune-protocol`

Arquivos prováveis:

- `src/lib.rs` — `PROTOCOL_MINOR = 13`; `methods::REPEAT_SET`; `RepeatSetParams`; campos opcionais em `PlaybackState`, `TrackStarted`, `StatusSnapshot` (`output`, `fallback`, `converted`); struct `TrackDetail`; struct `NegotiatedFormat` (ou reuso de `AudioFormat` aninhado); struct `FallbackInfo` sem `message`.
- `schema/v1/message.schema.json` — propriedades opcionais. Não tornar obrigatório o que o fixture 1.12 não tem. `trackResult` continua com `additionalProperties: true`.
- `src/fake.rs` — `repeat.set` guarda o modo e emite `playback.state` com `repeat`. `track` devolve `TrackDetail`, não objeto aberto.
- `docs/methods.md` — `repeat.set`; `previous`; `duration_ms = 0`; `position` no buffering; `format` = fonte; `output`, `converted` e `fallback`.
- `CHANGELOG.md` — entrada da wire 1.13 e do crate `0.11.0`.
- `Cargo.toml` — `0.10.0` → `0.11.0`. Campo público novo em struct que o core constrói: em 0.x isso é minor do artefato (ADR 0003). Wire `1.13`, tag `v1.13.0` se o dono criar.
- Fixtures da seção 3. `tests/schema.rs` e `tests/params_roundtrip.rs` cobrem o round-trip.

Testes primeiro:

1. `repeat.set` com `Off`, `All` e `One` faz round-trip. `mode` ausente ou `"off"` não é sucesso.
2. `fixtures/responses/track.json` valida contra o schema novo.
3. `track.detail.json` valida e não contém chave fora da tabela.
4. `status.json` e `track.started.json` validam sem `output`.
5. `status.output.json` valida com `output`, `converted` e `fallback` sem `message`.
6. `playback.state` com `repeat` valida; o fixture antigo sem `repeat` valida.

Gate:

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Não colocar segredo em fixture. Não comentar código.

### 4.2 `talune-core`

Arquivos prováveis:

- `crates/talune-engine-dispatch/src/lib.rs` — ramo `repeat.set`; `track` passa pelo normalizador em vez de `Ok(client.track(id))`.
- `crates/talune-api/src/catalog.rs` — função de normalização ao lado de `item_from_v1`. Não segundo parser no shell.
- `crates/talune-player/src/player.rs` — `previous`; `position`; retenção no fim; guarda de `emit_position`; `SetRepeat` publica e emite; preenche `output` / `fallback` / metadado.
- `crates/talune-player/src/output.rs` — `negotiated_format()` com default `None`.
- `crates/talune-player/src/resolver.rs` — não ganha metadado. Porta nova, separada, opcional.
- `Cargo.toml` — dependência `talune-protocol` de `0.10.0` para `0.11.0`. Versão do core: `0.1.1` se a porta nova tem default e não quebra implementador. Se a porta for obrigatória, `0.2.0` (quebra em 0.x sobe minor). Preferir default.

Testes primeiro, no player e no despacho, antes da produção:

1. `previous` com posição 3001 ms não muda o índice e busca 0.
2. `previous` com posição 3000 ms volta uma faixa.
3. `previous` na primeira faixa com posição ≤ 3000 busca 0.
4. Duração desconhecida publica `0`, não a posição.
5. Fim natural da última faixa: snapshot `Stopped` com posição final e duração conhecida.
6. `buffering = Some(true)` não emite `position`. Ao cair, emite um.
7. `repeat.set` com código válido muda `status.repeat` e emite `playback.state`. Código inválido não muda estado e devolve `invalid_request`.
8. Normalizador descarta chave desconhecida e descarta `image_id` com `://`. Não produz campo de URL além do molde `images`.
9. `track.started` leva metadado quando a porta responde, e omite quando a porta está ausente.
10. `negotiated_format() = None` força `bit_perfect` falso, omite `output` e omite `converted`. Formatos conhecidos e diferentes publicam `converted: true`. Iguais publicam `false`.

O teste de `One` + `next` manual só entra depois da resposta da seção 7. Não
codificar as duas regras.

Gate:

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Toolchain Windows: `stable-x86_64-pc-windows-gnu`, com `dlltool` no `PATH` para
o release. Atualizar `docs/status.md` e a spec de fila só na frase do casing,
sem implementar persistência.

### 4.3 `talune-audio`

Arquivos prováveis:

- `windows/sidecar/src/win.rs` — guardar o formato negociado ao lado da fonte; `bit_perfect()` compara; `negotiated_format()` devolve o negociado. Shared sem formato observável devolve `None` e `bit_perfect` falso.
- `interface/src/lib.rs` — método na trait `Output`, default `None`.
- `apple/apple-audio/src/format.rs` e `coreaudio.rs` — `is_bit_perfect` passa a exigir igualdade, não `holds`.

Testes primeiro:

1. Exclusivo com formatos iguais: `bit_perfect` verdadeiro.
2. Exclusivo com taxa diferente: falso.
3. Exclusivo com container mais largo: falso.
4. Shared: falso.
5. `format()` continua devolvendo a fonte. `negotiated_format()` devolve o negociado, ou `None`.

Gate Windows, na raiz do repo:

```powershell
cargo fmt --all --check
cargo build --release
cargo clippy --all-targets -- -D warnings
cargo test
```

Gate Apple, em macOS, em `apple/`:

```bash
cargo fmt --all --check
cargo build --release
cargo clippy --all-targets -- -D warnings
cargo test
```

O gate Windows não compila CoreAudio. A mudança de `format.rs` precisa do gate
Apple antes do merge dessa árvore. Não adicionar dependência de
`talune-protocol`. Mudar a assinatura da trait é condição de parada do
`AGENTS.md` do áudio: o default `None` é o corte que evita quebra, e o aceite
desta spec cobre a pergunta.

Artefato: `0.1.1` se o método tem default. Tag só o dono.

### 4.4 `talune-design`

Nenhuma mudança. Gate não roda.

### 4.5 `talune-client`

O fio não ganha método de inscrição. Eventos já existem. O que falta:

1. `engine/src/root.rs` abre o player e o servidor de sessão
   (`spawn_session`, por volta da linha 302) e não assina `Player::subscribe`
   (`talune-player/src/player.rs:169-170`). Nada chama `SessionHandle::emit` em
   produção; os `emit` achados estão em teste do sidecar. Falta um pump: para
   cada `PlayerEvent`, serializar o payload de protocolo já tipado e emitir em
   cada sessão viva. Traduzir variante para nome de evento é serialização, não
   regra. O pump não implementa previous, repeat, duração nem selo.
2. O servidor só emite com sessão aberta e família inscrita
   (`talune-audio/windows/sidecar/src/session/server.rs:349-355`).
   `docs/methods.md:213` diz que a v1 envia evento sem `subscribe`. O sidecar
   Windows não faz isso. A barra usa o caminho que existe: `session.open` +
   `session.subscribe`. Não criar um segundo canal sem inscrição.
3. `src-tauri/src/engine.rs:194-288` abre um pipe por comando, ignora linha que
   não é a response `id = 1` e fecha. `talune-engine-pipe` já tem `Client`,
   `session.subscribe` e sink (`crates/talune-engine-pipe/src/lib.rs:13-16`;
   famílias em `session.rs:34-36`). O shell passa a segurar um `Client`.
   Inscreve `playback`, `track`, `position`, `output` e `queue`. Comando e
   evento na mesma sessão, para o `seq` ser um só. Se um teste mostrar que o
   `Client` não consegue request e evento juntos, a correção é no crate de
   pipe, ainda sem regra de domínio.
4. O shell traduz evento em DTO e publica no canal já previsto em
   `docs/status.md:73-76`. DTO: ids, textos, `image_id`, posição, duração,
   estado, repeat, `bit_perfect`, formato fonte, formato `output` ou ausente,
   código de fallback ou ausente. Sem URL assinada, sem token, sem `Value` cru.
   `queue_status_of` (`engine.rs:93-117`) deixa de ser o único retrato: ele
   descarta repeat, buffering, volume e qualidade.
5. Comando Tauri novo entra em `src-tauri/build.rs` e na capability
   `allow-<comando>`. Comando é intenção (`repeat_set`, `queue_previous`), não
   espelho de campo. A UI chama `url_for` com o molde e o `image_id`. Se
   `url_for` devolve vazio, não há capa. Não logar a URL montada.

Testes primeiro:

1. Uma sessão recebe `playback.state` e `position` sem segundo connect.
2. O DTO não tem campo de token, código de dispositivo nem URL assinada.
3. O shell não contém a constante 3000 nem compara posição para decidir
   `previous`.
4. Engine com `protocol.minor` < 13: o comando de repeat não é enviado.
5. O selo lê `bit_perfect` e `converted`. Não há comparação de `sample_rate` na UI nem no shell.

Gate:

```powershell
npm ci
npm run check
npm run test
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`npm run build` precede o Cargo: o contexto do Tauri embute `dist/`. Artefato
do cliente: `0.2.0` se a superfície de comando cresce. Tag só o dono.

## 5. Máquina de estados do ponteiro

Autoridade: engine. A UI pode interpolar entre eventos, só no desenho, e
cancela a interpolação a cada evento. Pausa, buffering e janela oculta param a
interpolação. Isso não é contrato de fio.

| Estado | `position` | `playback.state` | `duration_ms` | `previous` | Fim de faixa |
| --- | --- | --- | --- | --- | --- |
| Sem faixa | não emite | `Stopped`, posição 0 | 0 | no-op | — |
| `Playing`, sem buffering | alvo 1 Hz, teto 4 Hz; um imediato após play, resume e seek | na transição | conhecida, ou 0 se desconhecida | > 3000 ms: seek 0, mesma faixa; senão volta | — |
| `Playing` + `buffering: true` | não emite | `buffering: true` e última posição | última conhecida, ou 0 | usa a última posição publicada | — |
| Buffering acabou | um evento | `buffering: false` | igual | igual | — |
| `Paused` | não emite | na transição; snapshot guarda a posição | igual | mesma regra dos 3 s | — |
| Seek | um evento | um evento | igual | — | — |
| Fim natural, há próxima | para a faixa que acabou | troca | da faixa nova, depois do `track.started` | — | `track.ended.completed = true`, depois `track.started` em 0 |
| Fim natural, fila esgotada | não emite mais | `Stopped` | duração conhecida retida; se era desconhecida, 0 | se a posição retida > 3000 ms, reinicia essa faixa | `completed = true`; snapshot não zera a posição |
| `next` manual | — | troca | da faixa nova | — | `completed = false`. Com `One`, ver seção 7 |
| `Stopped` após stop explícito | não emite | `Stopped` | a do snapshot no momento do stop | regra dos 3 s se ainda há posição retida | — |

Repeat, à parte do ponteiro:

| Modo | Fim natural | `next` manual (proposto, seção 7) |
| --- | --- | --- |
| `Off` | próxima, ou para no fim | próxima, ou para no fim |
| `All` | próxima, ou volta à primeira | próxima, ou volta à primeira |
| `One` | mesma faixa | proposto: avança como `Off`. Hoje o core repete, porque `skip` usa `following` (`player.rs:871-872,1416-1426`) |

`previous` não consulta o modo de repeat.

## 6. Riscos e reversão

| Risco | Quem quebra | Mitigação | Reversão |
| --- | --- | --- | --- |
| `previous` muda de efeito | Cliente 1.12 contra engine 1.13 | Aceite explícito. Sem flag, porque a regra não pode divergir por cliente | Reverter o commit do core. Não dá para desfazer com campo opcional. Não reescrever tag publicada |
| `track` deixa de encaminhar chave crua | Cliente 1.12 que lia chave não publicada | Fixture publicado só tem `id` e `title`. Schema continua aberto para leitura. Engine 1.13 não emite o resto, para URL assinada não cruzar | Reverter o normalizador. O tipo opcional pode ficar |
| `bit_perfect` fica mais raro | UI 1.12 mostra menos selo verdadeiro | O campo sempre significou bit-perfect. A implementação mentia. Valor mais estrito é correção da invariante 6 | Reverter o commit de áudio. O objeto `output` pode ficar ausente |
| `duration_ms = 0` durante playback | UI 1.12 pode tratar 0 como vazio | Antes, esse caso vinha com duração = posição, já errado | Reverter o commit do player |
| `position` some no buffering | UI que desenhava o tick durante a espera | A doc já proibia o tick. A barra precisa congelar sem filtrar no shell | Reverter a guarda. A doc ficaria mentindo de novo; não é o plano |
| Tag `v1.13.0` cedo demais | Não há PATCH de wire. Campo publicado não sai sem major | Não taguear antes dos aceites da seção 7. Tag não se move e não se apaga | Próxima minor só adiciona. Não remove campo para "desfazer" |
| Pump de evento duplica sessão | Dois connects, dois `seq` | Um `Client` por processo de UI. Comando e evento no mesmo `session_id` | Voltar ao request/response não apaga o contrato; a barra fica cega de novo |
| Fixture `repeat: "off"` alinhado para `"Off"` | Teste que comparava o fixture byte a byte | Schema aceita os dois. O engine já emite maiúsculo | Manter o fixture novo. Não reintroduzir minúsculo como código válido de comando |

Cliente 1.12 contra engine 1.13: ignora campo novo (regra 5 do protocolo). Não
envia `repeat.set`. Recebe a regra nova de `previous` e o `bit_perfect` mais
estrito, se esses commits estiverem no engine. Por isso o cliente novo e o
core da regra de 3 s sobem juntos. O cliente novo não implementa fallback
local de 3 s: se o core for revertido, o botão fica semanticamente velho até
o core voltar. Isso é preferível a duas regras.

Rollback de tag: se `v1.13.0` já foi publicada, não reescrever. Correção de
forma é `v1.14.0` aditiva, ou major se for preciso remover. Correção sem forma
nova é PATCH do crate, sem tag de wire nova.

## 7. Perguntas abertas

Cada uma bloqueia só o que a própria linha diz. O resto da v1.13 pode ir a PR
antes da resposta, menos o ramo citado.

1. **`One` + `next` manual: avança ou repete?** Hoje repete
   (`player.rs:871-872,1416-1426`). Recomendação: `next` manual avança como
   `Off`; `One` vale só no fim natural. Bloqueia só esse ramo do player. Não
   bloqueia `repeat.set`.
2. **Aceitar a regra de 3 s dentro da minor?** Muda o efeito de `previous` sem
   mudar a forma. ADR 0003 chamaria isso de major. Recomendação: aceitar nesta
   minor. A alternativa é a regra nos cinco alvos, o que a arquitetura proíbe.
   Não subir major por isso. Bloqueia o commit do `previous` e a tag.
3. **Aceitar o aperto do resultado de `track` dentro da minor?** O engine deixa
   de encaminhar o objeto cru. Forma publicada (`id`, `title`) permanece.
   Recomendação: aceitar. Sem isso a barra não tem metadado tipado e o shell
   não pode filtrar segredo sem virar normalizador. Método novo
   (`track.detail`) evitaria o aperto e obrigaria a barra a dois resultados;
   não é o corte desta spec. Bloqueia o normalizador e a tag.
4. **`bit_perfect` inclui volume 1.0 e fonte não lossy?** Recomendação: não. O
   bool é a invariante 6 (exclusivo + formatos iguais). Volume e tier já têm
   campo. Ganho do device fica fora, declarado no tooltip. Não bloqueia o PR
   de áudio se a recomendação for a regra até resposta contrária.
5. **CoreAudio deixa `holds` e passa a exigir igualdade?** Recomendação: sim,
   no mesmo PR do WASAPI. Senão o selo significa coisas diferentes por alvo.
   Bloqueia o merge da árvore Apple, não o WASAPI.
6. **Repeat em disco nesta minor?** Recomendação: não. Memória + `status.repeat`
   bastam para a barra. Settings e o JSON da fila ficam na spec de
   persistência, com o código maiúsculo do fio. Não bloqueia nada desta spec.
7. **Tag `v1.13.0` antes das respostas 2 e 3?** Recomendação: não. O dono cria
   a tag só depois desses dois aceites. Agente não cria tag.

Fora destas perguntas, mute, trava de volume, favorito, letra e escopo de
shuffle não voltam para esta minor.

## 8. Ordem de entrega

Um PR por repo, squash em `develop`, um commit por repo. Mensagem no padrão
Conventional Commits. Não commitar em `main`. Não usar `--no-verify`. Tag só o
dono, e tag não existe sem entrada no `CHANGELOG.md`.

| Ordem | Repo | Branch | Commit | Tag proposta |
| --- | --- | --- | --- | --- |
| 1 | `talune-protocol` | `feat/wire-v1-13-barra` | `feat(protocol): add player-bar fields for wire 1.13` | `v1.13.0` depois das respostas 2 e 3. Crate `0.11.0`. Wire 1.13 |
| 2a | `talune-audio` | `fix/bit-perfect-format-equality` | `fix(wasapi): report bit-perfect only when formats match` | artefato `v0.1.1`, se o dono taguear. Pode abrir em paralelo com o protocolo |
| 2b | `talune-core` | `feat/player-bar-rules` | `feat(player): normalize track detail and own bar rules` | artefato `v0.1.1` com porta default. Sobe a dependência do protocolo para `0.11.0`. O commit de `previous` espera a resposta 2 |
| 3 | `talune-client` | `feat/player-bar-events` | `feat(shell): stream engine events into the player bar` | artefato `v0.2.0` se houver comando novo. Depois do core e do áudio |
| — | `talune-design` | — | nenhum | nenhuma |

Dentro do core, o commit pode ser um só no squash do PR. Se o dono ainda não
respondeu a pergunta 2, o PR do core entra sem a regra de 3 s e um segundo PR
`fix(player): restart track when previous is past 3s` entra depois do aceite.
Não misturar esse comportamento num commit já mergeado sem o aceite.

Ordem de tag, se o dono taguear: protocolo `v1.13.0`, depois core, áudio e
cliente. Não taguear o cliente antes do protocolo quando o shell passa a exigir
minor >= 13 para `repeat.set`.

Atualizar no mesmo commit de cada repo, quando o comportamento mudar:
`CHANGELOG.md`, `docs/status.md` e, no protocolo, `docs/methods.md`. Não atualizar
a consolidação do cliente: ela é registro da análise, não o contrato.

## 9. Fontes lidas

- `talune-client/docs/specs/2026-11-05-player-fronteira-consolidada.md`
- `talune-protocol/src/lib.rs` (versão, métodos, `repeat_modes`, `ImageTemplate`, `PlaybackState`, `TrackStarted`, `StatusSnapshot`, `OutputFallback`)
- `talune-protocol/schema/v1/message.schema.json` (`trackResult`, `statusSnapshot`)
- `talune-protocol/fixtures/responses/track.json`, `status.json`, `fixtures/events/track.started.json`, `playback.state.json`, `output.fallback.json`, `fixtures/requests/track.json`, `volume.set.json`
- `talune-protocol/docs/methods.md`, `docs/versioning.md`, `docs/specs/2026-11-02-quality-set.md`, `CHANGELOG.md`, `Cargo.toml`, `AGENTS.md`
- `docs/adr/0003-wire-and-artifact-versioning.md`
- `docs/adr/0005-hard-layer-rule-client-vs-rust.md`
- `talune-core/crates/talune-engine-dispatch/src/lib.rs`
- `talune-core/crates/talune-api/src/v1.rs`, `crates/talune-api/src/catalog.rs`
- `talune-core/crates/talune-player/src/player.rs`, `output.rs`, `resolver.rs`, `quality.rs`
- `talune-core/crates/talune-library/src/lib.rs`
- `talune-core/crates/talune-engine-pipe/src/lib.rs`, `session.rs`
- `talune-core/docs/specs/2026-11-01-queue-persistence.md`
- `talune-core/Cargo.toml`, `AGENTS.md`
- `talune-audio/windows/sidecar/src/win.rs`
- `talune-audio/windows/sidecar/src/session/server.rs`, `protocol.rs`
- `talune-audio/apple/apple-audio/src/format.rs`, `coreaudio.rs`
- `talune-audio/interface/src/lib.rs`
- `talune-audio/AGENTS.md`
- `talune-client/src-tauri/src/engine.rs`
- `talune-client/engine/src/root.rs`
- `talune-client/docs/status.md`
- `talune-client/AGENTS.md`

Os três originais da consolidação não foram relidos por inteiro. A consolidação
já traz o veredito com caminho e linha, e as linhas citadas acima foram
relidas no código.
