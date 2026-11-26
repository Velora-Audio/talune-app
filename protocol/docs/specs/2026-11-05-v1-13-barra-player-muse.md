# Spec v1.13 mínima para a barra do player

Data: 2026-11-05. Status: proposta, aguarda decisão do dono. Idioma: português do Brasil.
Wire atual: 1.12 publicada. Wire proposta: 1.13 aditiva. Sem segredo, sem nome de app de terceiro.

## 1. Objetivo e critério de sucesso

Permitir que o cliente construa a barra do player sem violar a regra de camada: UI só exibe e pede, regra mora no core, áudio só toca SO, segredo nunca cruza para o WebView.

Critério mensurável: com wire 1.13 e cliente atualizado, a barra executa play, pause, resume, stop, seek, next, previous, volume, exclusive, seleção de device, seleção de qualidade, ciclo de repeat e shuffle com seed e pivô; exibe título, artista, álbum, capa, posição, duração, tier de qualidade e selo de saída honesto; recebe `playback.state`, `position`, `track.started` e `track.ended` ao vivo; trata duração desconhecida, fim de fila e buffering conforme contrato; nenhum `Value` cru de provedor chega ao WebView; cliente com wire 1.12 continua funcionando contra engine 1.13.

## 2. Escopo e fora de escopo

Dentro do escopo, somente o mínimo upstream:

1. `repeat.set` com semântica de `One` diante de `next` manual definida.
2. `TrackDetail` tipado no resultado de `track` e metadados opcionais em `track.started`, com normalização no core.
3. Selo de qualidade honesto: correção do `bit_perfect` no WASAPI, semântica de `format` fonte contra saída, objeto `output` mínimo e `fallback` estruturado.
4. Regra do `previous` com 3 s movida para o core.
5. Duração 0 como desconhecida, posição final no fim da fila, `position` durante buffering com divergência código contra doc resolvida.
6. Entrega de eventos ao vivo no cliente: o que falta em `talune-engine-pipe` e no shell, sem criar regra de negócio no shell.

Fora de escopo, adiado com motivo:

| Item | Motivo do adiamento |
| --- | --- |
| Favorito com escrita (`favorite.set`) | Botão nasce desabilitado com tooltip honesto; leitura via `library.query` com filtro `favorites` já atende exibição. Proposta existe na consolidação, vai para minor seguinte. |
| Letra normalizada (`LyricsResult`) | Barra não exibe letra; resultado cru repassado hoje não pode ir ao WebView, então a UI ignora até a retipagem. |
| Escopo de shuffle (`scope`) | Spec pronta sem implementação; barra funciona com `seed` e `pivô` atuais. Entra na próxima minor sem travar a barra. |
| Settings persistentes (`settings.get/set` no despacho) | Barra funciona sem persistência na sessão; despacho hoje responde `unsupported_method`. Persistência é funcionalidade própria, não pré-requisito visual. |
| Mute no wire (`muted`) | Divergência entre propostas; sem decisão do dono não entra no mínimo. Volume com `force` já existe. |
| Volume com campos novos (`volume_preferred`, `volume_locked`, `volume_lock_reason`) | UI distingue trava hoje por `volume_forced` e `mode`; campos novos são melhoria, não bloqueio. |
| `search` com `seed` | Melhoria de reprodutibilidade, sem efeito na barra. |

Nenhum item acima é pré-requisito oculto do escopo. A barra pinta, toca, progride e declara honestidade sem eles.

## 3. Contrato proposto (wire 1.13, tudo aditivo)

Convenções: campo novo é opcional com `skip_serializing_if`; código string extensível, nunca enum fechado; valor desconhecido em comando de estado responde `invalid_request`; engine antigo responde `unsupported_method`; cliente só envia campo novo quando `hello.protocol.minor >= 13`.

### 3.1 `repeat.set` (novo método)

| Aspecto | Definição |
| --- | --- |
| Nome | `repeat.set` |
| Params | `{ "mode": "Off" \| "All" \| "One" }`, códigos capitalizados de `repeat_modes` (`lib.rs:425-429`) |
| Resultado | `{}` |
| Versão | 1.13, aditivo |
| Compatibilidade | Método novo; engine 1.12 responde `unsupported_method`; cliente 1.12 nunca chama |
| Erros | `mode` ausente ou desconhecido: `invalid_request`; fila vazia: aceita e ecoa, sem efeito até haver faixa |

Exemplo de request:

```json
{"type": "request", "id": 7, "method": "repeat.set", "params": {"mode": "All"}}
```

Exemplo de response:

```json
{"type": "response", "id": 7, "method": "repeat.set", "result": {}}
```

Efeito observável: `status.repeat` e `playback.state` passam a ecoar o modo; troca emite `playback.state` (hoje `SetRepeat` não emite evento, `player.rs:569-572`). Fixture a criar: `fixtures/requests/repeat_set.json`, `fixtures/responses/repeat_set.json`, erro `repeat_set_invalid.json`.

Semântica de `One` com `next` manual: pergunta ao dono na seção 7. Recomendação desta spec: `next` manual sempre avança; `One` vale só para fim natural. Comportamento atual do core é repetir (`following` devolve o mesmo índice em `One`, `player.rs:867-877`; `skip` usa `following`, `player.rs:1416-1436`). Implementação separa `following` natural de avanço manual, sem mudar wire.

### 3.2 `TrackDetail` e metadados em `track.started`

Resultado de `track` hoje é `Value` cru do provedor (`dispatch/src/lib.rs:271-278`; `talune-api/src/v1.rs:424-430`); schema declara objeto aberto (`schema/v1/message.schema.json`). Normalização madura só existe no catálogo (`talune-api/src/catalog.rs:1180-1257`).

Proposta 1.13 mínima, sem retipagem completa:

| Campo em `track.started` | Tipo | Regra |
| --- | --- | --- |
| `title` | `string?` | Nome da faixa, texto puro |
| `artist` | `string?` | Nome do artista principal, texto puro |
| `album` | `string?` | Título do álbum, texto puro |
| `image_id` | `string?` | Id opaco para `ImageTemplate.url_for`; nunca URL; vazio ou com `://` é omitido (`lib.rs:1091-1101`) |
| `duration_ms` | `u64?` | Duração conhecida em ms; 0 ou ausente significa desconhecida |

Compatibilidade: todos opcionais; `track.started` sem os campos continua válido (冻 compatível com fixtures 1.12). Normalização mora no core, nunca no cliente e nunca no shell. `track` segue retornando o detalhe cru na 1.13; a retipagem completa para `TrackDetail` (título, artista, álbum, capa via `ImageTemplate`/`image_id`, duração, faixa, disco, qualidade, disponibilidade, favorito) fica para a minor seguinte com fixtures de compatibilidade, conforme reconciliação da análise consolidada.

Exemplo de `track.started` 1.13:

```json
{
  "type": "event",
  "event": "track.started",
  "payload": {
    "track_id": 4821,
    "index": 3,
    "sample_rate": 44100,
    "channels": 2,
    "bits": 16,
    "valid_bits": 16,
    "bit_perfect": false,
    "mode": "shared",
    "quality_tier": "lossless",
    "quality_label": "FLAC 16/44",
    "title": "Faixa exemplo",
    "artist": "Artista exemplo",
    "album": "Álbum exemplo",
    "image_id": "aaaa/bbbb/cccc",
    "duration_ms": 213000
  }
}
```

Fixture a criar: `fixtures/events/track_started_with_metadata.json` e variante sem metadados (igual à 1.12).

### 3.3 Selo de qualidade honesto

Fatos confirmados: `format` do snapshot é o fluxo decodificado, não o formato do DAC (`WasapiOutput` guarda `format: source`, `win.rs:197`, devolve em `format()`, `win.rs:365-368`; shared usa `autoconvert: true`, `win.rs:669-677`). WASAPI declara `bit_perfect` só por `mode == Exclusive` (`win.rs:374-376`), enquanto CoreAudio exige exclusivo mais formato e canais (`format.rs:37-39`; `coreaudio.rs:241-243,454`). A invariante 6 de `talune-audio/AGENTS.md` exige formato negociado igual ao decodificado.

Mudanças 1.13:

| Campo | Onde | Tipo | Semântica |
| --- | --- | --- | --- |
| Correção WASAPI | áudio, sem wire | — | `bit_perfect()` passa a exigir exclusivo mais formato negociado igual ao decodificado e canais iguais, mesma regra do CoreAudio |
| `format` | `status`, `track.started` | existente | Documentado como fonte decodificada; nunca lido como saída do DAC |
| `output?` | `status`, `track.started` | objeto opcional | Formato real de saída quando conhecido |
| `output.mode` | dentro de `output` | `string` | `exclusive` ou `shared` |
| `output.sample_rate` | dentro de `output` | `u32` | Taxa negociada com o device |
| `output.channels` | dentro de `output` | `u16` | Canais negociados |
| `output.bits` | dentro de `output` | `u16` | Tamanho do contêiner |
| `output.valid_bits` | dentro de `output` | `u16` | Bits válidos da fonte |
| `output.bit_perfect` | dentro de `output` | `bool` | Resultado da regra corrigida |
| `output.converted?` | dentro de `output` | `bool?` | `true` quando o caminho converteu ou reamostrou |
| `output.fallback?` | dentro de `output` | objeto | `{ "requested_mode": string, "mode": string, "code": string }`, espelha `OutputFallback` existente (`lib.rs:1340-1345`) |
| `output.device_id?`, `output.device_name?` | dentro de `output` | `string?` | Identificação informativa, sem escrita |

Sem `quality_requested`, sem `codec`, sem `bitrate_kbps` na 1.13: mínimo sem inflar o contrato. `quality_tier` e `quality_label` existentes continuam (tier servido vence, `quality.rs:19-27`).

Exemplo de snapshot com saída:

```json
{
  "status": "playing",
  "track_id": 4821,
  "index": 3,
  "position_ms": 41000,
  "duration_ms": 213000,
  "sample_rate": 44100,
  "channels": 2,
  "bits": 16,
  "valid_bits": 16,
  "bit_perfect": false,
  "repeat": "Off",
  "volume": 0.8,
  "output": {"mode": "shared", "sample_rate": 48000, "channels": 2, "bits": 32, "valid_bits": 16, "bit_perfect": false, "converted": true}
}
```

Regra de exibição: selo principal usa `output` quando presente; sem `output`, usa fonte com marcador de fonte, nunca afirmação de saída. Fixture a criar: `fixtures/events/track_started_with_output.json`, `fixtures/responses/status_with_output.json`.

### 3.4 `previous` com 3 s no core

Core hoje sempre volta uma faixa (`player.rs:1404-1414`); cliente antigo aplicava `position_ms > 3000` reiniciando (`talune-windows`, `app/src/queue.rs:161-169`). Método `previous` e doc (`methods.md:47-48`) não citam limiar.

Proposta sem wire: `previous` no core passa a ser: posição acima de 3000 ms reinicia a faixa (`seek(0.0)`); posição até 3000 ms volta uma faixa ou reinicia quando na primeira. Limiar fixo de 3000 ms, sem parâmetro no wire. Compatibilidade: mudança de comportamento documentada; cliente antigo local já fazia o mesmo, então convergência, não quebra.

### 3.5 Duração, fim de fila e `position` em buffering

Três correções, uma com decisão de doc contra código:

| Caso | Problema | Decisão 1.13 |
| --- | --- | --- |
| Duração desconhecida | `total_frames = None` publica `duration = position` (`player.rs:1891-1894`), barra em 100% | Publicar `duration_ms = 0`; documentar 0 como desconhecida; UI mostra indeterminado, sem seek proporcional |
| Fim da fila | `position()` sem segmento devolve `(0,0)` e `Stopped` pós-fim zera o ponteiro (`player.rs:1881-1898,1222`) | Manter última posição final: ao terminar a última faixa sem autoplay, publicar `position_ms = duration_ms` da faixa encerrada em `status`, `playback.state` e `track.ended`; `track.ended.completed` distingue fim natural de troca (`lib.rs:1219-1223`; `player.rs:1214` contra `:1424`) |
| `position` durante buffering | Doc diz "enquanto `Playing` e não há `buffering`" (`methods.md:216-220`); código emite com `status == Playing` sem checar `buffering` (`player.rs:1870-1875`) | Vale o código: emitir durante `Playing` mesmo com `buffering: true`; corrigir a doc na 1.13. Motivo: `buffering` viaja em `playback.state` e snapshot; suprimir `position` esconderia o ponto de retomada e quebraria interpolação. Nenhum campo novo |

### 3.6 Eventos ao vivo no cliente

Fatos: `talune-engine-pipe` tem sessão com `open`, `subscribe` por família, `seq` único e entrega ordenada (testes `real_serve.rs`, `named_pipe_client.rs`; `README.md:65-116`). O shell do cliente abre uma conexão por comando: conecta, troca hello, envia um request com `id: 1`, espera a response e fecha (`engine.rs:193-288`); eventos fora de response são descartados (`is_response` em `:265-272`). Sem ponte de eventos (`talune-client/docs/status.md:73-76`); comandos Tauri novos seguem request/response com `refresh_and_emit` (`commands/mod.rs:107-111`).

O que falta, sem criar regra de negócio no shell:

1. Conexão de assinatura persistente no shell: após o hello, enviar `session.open` e `session.subscribe` para as famílias `playback`, `track`, `position`, `queue`, `device`, `output` e manter a leitura em tarefa de fundo por conexão, com `seq` para detectar lacuna e ressubscrição com backoff.
2. Tradução mecânica evento para evento Tauri: cada evento do engine vira um evento Tauri de mesmo nome com payload filtrado em DTO explícito (posição, duração, status, ids, metadados de texto, `output`, `buffering`, `source`); nenhum `Value` cru, nenhuma URL, nenhum segredo.
3. Comandos continuam request/response na conexão curta; a conexão de eventos nunca envia comando de domínio.
4. Supervisão de processo continua em `talune-engine-pipe` (reconexão, timeout, `Stale`/`Offline` como `ClientEvent`); o shell só reflete `engine_unavailable` e reabre a assinatura.

Sem mudança de wire: `session.open` e `session.subscribe` já existem no transporte. A 1.13 documenta as famílias que a barra assina e o comportamento sem assinatura (polling de `status` como degradação).

## 4. Mudanças por repositório

Ordem obrigatória: protocolo, core, áudio, design, cliente.

### 4.1 `talune-protocol`

Arquivos prováveis: `src/lib.rs` (método `REPEAT_SET`, `RepeatSetParams`, campos opcionais em `TrackStarted` e `StatusSnapshot`, struct `OutputSnapshot`, doc de `format` e de duração 0), `schema/v1/message.schema.json` (método, params, campos novos), `docs/methods.md` (repeat, `previous` 3 s, `position` em buffering, `format` fonte contra `output`), `docs/versioning.md`, `fixtures/` e `src/fake.rs` (`repeat.set`, status com `output`, `track.started` com metadados).

Testes a escrever primeiro: round-trip de `RepeatSetParams`; `repeat.set` com modo desconhecido recusa `invalid_request`; `track.started` 1.12 sem metadados continua válido; snapshot com e sem `output` valida no schema; cobertura de métodos inclui o novo método; `FakeDaemon` responde `repeat.set` e ecoa em `status`.

Gate: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, conforme `talune-protocol/AGENTS.md`.

### 4.2 `talune-core`

Crates: `talune-engine-dispatch` (ramo `repeat.set`, validação de `mode`, eco em `status`; repasse de metadados e de `output` sem normalizar no despacho), `talune-player` (comando `SetRepeat` com emissão de estado; separação de `following` natural contra avanço manual pendente de decisão; `previous` com 3 s; duração 0; posição final no fim da fila; `publish` com `output` e metadados vindos do resolver), `talune-api` (`track` cru continua, normalização mínima de metadados para `track.started` reaproveitando `catalog.rs:1180-1257`), `talune-engine-pipe` (nenhuma mudança de protocolo de transporte; apenas garantir `session.subscribe` por família documentado para a barra).

Arquivos prováveis: `crates/talune-engine-dispatch/src/lib.rs:110-331`, `crates/talune-engine-dispatch/src/queue.rs`, `crates/talune-player/src/player.rs` (`following:867-877`, `previous:1404-1414`, `skip:1416-1436`, `position:1881-1903`, `publish:1909-1949`, `emit_position:1870-1875`, `SetRepeat:569-572`, `SetVolume:575-578`), `crates/talune-api/src/v1.rs:416-430`, `crates/talune-api/src/catalog.rs`.

Testes a escrever primeiro: `repeat.set` válido troca `status.repeat`; modo desconhecido dá `invalid_request`; `One` com `next` manual segue a decisão; `previous` acima de 3 s reinicia e até 3 s volta; duração desconhecida publica 0; fim de fila mantém posição final com `completed: true`; `track.started` carrega metadados e `output` quando disponíveis e omite quando ausentes.

Gate: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release`.

### 4.3 `talune-audio`

Arquivos prováveis: `windows/sidecar/src/win.rs:365-376` (correção do `bit_perfect`), `interface/src/lib.rs:76-89` (doc da porta `Output`), `apple/apple-audio/src/format.rs:37-39` e `coreaudio.rs:233-243` (referência, sem mudança), `windows/sidecar/src/win.rs:491-537,669-677` (fallback e autoconvert documentados para preencher `converted` e `fallback`).

Testes a escrever primeiro: exclusivo com formato igual declara `bit_perfect true`; exclusivo com formato diferente declara `false`; shared sempre `false` mesmo com formato igual; fallback `Busy` e `FormatUnsupported` preenche `requested_mode`, `mode` e `code`.

Gate Windows na raiz e gate Apple em `apple/`, conforme `talune-audio/AGENTS.md`, incluindo `cargo build --release`.

### 4.4 `talune-design`

Nenhuma mudança de token. Se a barra precisar de ícone de repeat, selo de qualidade ou estado indeterminado, usa token existente; novo asset só com spec própria. Sem gate de contrato aqui.

### 4.5 `talune-client`

Arquivos prováveis: `src-tauri/src/engine.rs:88-288` (assinatura persistente, DTOs de evento, comandos novos sobre wire existente), `src-tauri/src/commands/mod.rs`, `src-tauri/src/lib.rs:12-21` e `src-tauri/commands.rs` (registro de comandos), `src-tauri/capabilities/main.json` (`allow-<comando>` por comando), `src/lib/ipc/types.ts` e `src/lib/ipc/boundary.test.ts` (tipos sem segredo, sem `{@html}`).

Comandos Tauri novos possíveis hoje, sem esperar wire: `volume_set`, `seek`, `queue_previous`, `queue_shuffle`, `queue_unshuffle`, `queue_set`, `exclusive_set`, `quality_set`, `devices_list`, `device_select`, `library_query`. `repeat.set` entra após a tag 1.13; até lá botão desabilitado com tooltip. `track` e `lyrics` crus não sobem ao WebView sem filtragem em DTO mínimo.

Gate: `npm ci`, `npm run check`, `npm run test`, `npm run build`, depois `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` em `src-tauri`.

## 5. Máquina de estados e eventos

Estados vêm de `playback_states`; `repeat` vem de `repeat_modes`; tudo código string extensível.

| Estado | `position` | `playback.state` | `track.started/ended` | Nota para a barra |
| --- | --- | --- | --- | --- |
| `Stopped`, sem faixa | Não emite | Snapshot com `track_id: null`, posição 0 | Nada | Barra zerada |
| `Stopped`, fim de fila | Não emite | `position_ms = duration_ms` final | `track.ended { completed: true }` | Ponteiro fica no fim, não zera |
| `Playing` sem buffering | 1 Hz alvo, teto 4 Hz | Com posição, duração, `output`, `source`, qualidade | `track.started` com metadados na troca | Interpolação cosmética entre eventos, relógio monotônico |
| `Playing` com `buffering: true` | Continua emitindo (decisão 1.13) | `buffering: true` | Nada novo | Ponteiro congela no último valor; indicador de espera |
| `Paused` | Não emite | Com última posição | Nada | Ponteiro congela; DTO carrega último valor |
| `seek` | Emite posição e estado logo após | Reemite | Nada | Eco otimista opcional com reconciliação pelo evento |
| `next` manual | Troca de faixa | Reemite | `track.ended { completed: false }` mais `track.started` | Em `One`, avança conforme decisão recomendada |
| `previous` | Troca ou reinício | Reemite | `track.ended { completed: false }` quando troca; só posição quando reinicia | Limiar 3 s no core |
| `repeat.set` | Nada | Reemite com novo `repeat` | Nada | Sem evento próprio |
| `output.fallback` | Nada | Reemite com `output` e `fallback_reason` | Opcional `track.started` republicado | Selo atualiza sem trocar de faixa |
| `device.lost/recovered` | Pausa emissão se sair de `Playing` | Reemite | Nada | Barra mostra device e motivo |

## 6. Riscos e reversão

| Risco | Mitigação |
| --- | --- |
| Cliente 1.12 contra engine 1.13 | Tudo aditivo; campo novo opcional e ignorado; método novo nunca chamado pelo cliente antigo; fixtures de compat 1.12 no CI |
| Engine 1.12 contra cliente 1.13 | Cliente só envia `repeat.set` e lê campo novo quando `minor >= 13`; sem `output`, selo mostra fonte com marcador; sem `repeat.set`, botão desabilitado |
| `One` com `next` manual decide errado | Decisão explícita do dono antes de implementar; comportamento atual documentado; troca é de core sem wire, reversível em patch |
| `previous` 3 s quebra teste antigo | Atualizar doc e teste juntos; limiar constante única; sem parâmetro no wire |
| `bit_perfect` corrigido apaga selo onde havia falso positivo | Esperado e honesto; tooltip declara que ganho do device não é verificado; sem `output`, UI não afirma saída |
| Eventos ao vivo sem assinatura | Degradação definida: polling de `status`; sem regra no shell; reconexão com `seq` evita ponteiro repetido |
| Tag errada | Só o dono cria tag; tag `v1.13.0` exige entrada `## [1.13.0]` no `CHANGELOG.md` do protocolo com versão do crate; nunca reescrever tag; reversão é nova minor ou patch com `unsupported_method` caindo para o caminho 1.12 |

Rollback: reverter tag do protocolo exige bump de minor seguinte, nunca mover tag publicada (ADR 0003). Core, áudio e cliente revertem por commit atômico próprio, um por repo.

## 7. Perguntas ao dono, cada uma com recomendação

1. `One` com `next` manual repete ou avança? Recomendação: avança; `One` vale só para fim natural.
2. `previous` com 3 s no core? Recomendação: sim, limiar fixo de 3000 ms.
3. `position` durante buffering continua emitindo? Recomendação: sim, vale o código, corrige a doc.
4. Selo principal usa saída ou fonte? Recomendação: `output` quando presente; sem `output`, fonte com marcador, nunca afirmação de saída.
5. `bit_perfect` com ganho do device não verificável? Recomendação: definição digital (exclusivo mais formato igual mais volume do app 1.0 mais fonte não lossy) com tooltip declarando o limite.
6. Mute entra no wire? Recomendação: fora da 1.13 mínima; decidir em minor própria. Esta spec não inclui `muted`.
7. Trava de volume explicada (`volume_locked`, `volume_lock_reason`)? Recomendação: fora da 1.13 mínima; `volume_forced` e `mode` bastam para a barra.
8. Metadados em `track.started`: só `image_id` ou completos opcionais? Recomendação: completos opcionais (`title`, `artist`, `album`, `image_id`, `duration_ms`).
9. Uma minor ou duas para o restante (favorito, letra tipada, `TrackDetail` completo, settings, scope)? Recomendação: duas, 1.13 controle mais honestidade, 1.14 retipagem mais settings, cada uma com spec e fixtures.
10. Interpolação do ponteiro entre eventos? Recomendação: sim, cosmética, cancelada a cada evento, parada em pausa, buffering e oculto.
11. Volume do sistema no wire? Recomendação: leitura opcional e informativa em minor futura, nunca escrita.

## 8. Ordem de entrega em PRs atômicos e tag

Um commit por repo, Conventional Commits, na ordem protocolo, core, áudio, design, cliente.

| PR | Repo | Conteúdo | Tag |
| --- | --- | --- | --- |
| 1 | `talune-protocol` | Spec esta, tipos, schema, fixtures, `FakeDaemon`, bump `PROTOCOL_MINOR` 13, `CHANGELOG.md` com versão do crate | `v1.13.0` (só o dono cria) |
| 2 | `talune-core` | Despacho `repeat.set`, player (`repeat`, `previous` 3 s, duração 0, posição final, `position` mantido, `output` e metadados no publish), testes | Artefato próprio, sem tag de wire |
| 3 | `talune-audio` | Correção `bit_perfect` WASAPI, preenchimento de `converted` e `fallback`, testes, `CHANGELOG.md` | Artefato próprio |
| 4 | `talune-design` | Nada, salvo asset pedido em spec própria | Artefato próprio se houver |
| 5 | `talune-client` | Assinatura de eventos, DTOs, comandos sobre wire 1.13, barra com guarda `minor >= 13` | Artefato próprio |

Cada PR com gate verde do repo antes do próximo. Cliente 1.12 segue válido durante a janela.

## 9. Fontes lidas

- `talune-protocol/src/lib.rs` (versão `:5-6`; métodos `:280-344`; eventos `:347-359`; `repeat_modes :425-429`; `AudioFormat :613-617`; `ImageTemplate :1075-1101`; `PlaybackState :1186-1197`; `TrackStarted :1200-1216`; `TrackEnded :1219-1223`; `Position :1226-1229`; `VolumeSetParams :1310-1314`; `StatusSnapshot :1375-1409`)
- `talune-protocol/CHANGELOG.md` (1.12 `:39-48`; 1.11 `:50-74`; 1.4 `:241-253`)
- `talune-protocol/docs/methods.md` (`status :15`; `next/previous :23`; `volume/previous :47-48`; eventos `:194-205`; `position :216-220`; códigos `:232-235`)
- `talune-protocol/docs/specs/2026-11-02-queue-shuffle-scope.md`, `2026-11-02-quality-set.md`, `2026-11-01-queue-persistence.md:85-99`, `2026-11-04-params-and-seq.md`
- `talune-protocol/schema/v1/message.schema.json:2568-2575`
- `talune-protocol/src/fake.rs:460`
- `talune-core/crates/talune-engine-dispatch/src/lib.rs:110-331` (ramos vivos; `settings` sem ramo `:326-329`; `track :271-278`; `lyrics :279-286`)
- `talune-core/crates/talune-engine-dispatch/src/queue.rs:8-67,77-79`, `src/search.rs:22-109`
- `talune-core/crates/talune-player/src/player.rs` (`Repeat :33-49`; `set_repeat :217-219`; `set_volume :229,575-578`; `following :867-877`; `previous :1404-1414`; `skip :1416-1436`; `seek :1438-1460`; `position :1881-1903`; `volume_locked :1905-1907`; `publish :1909-1949`; `emit_position :1870-1875`; `finish :1234-1246`; fim de fila `:1204-1223`)
- `talune-core/crates/talune-player/src/shuffle.rs:5-22`, `src/quality.rs:19-42`
- `talune-core/crates/talune-api/src/v1.rs:416-430`, `src/catalog.rs:995-1002,1180-1257`
- `talune-core/crates/talune-engine-pipe` (`README.md:65-116`; testes `real_serve.rs`, `named_pipe_client.rs`)
- `talune-audio/interface/src/lib.rs:76-89`, `windows/sidecar/src/win.rs:197,365-376,491-537,669-677`, `apple/apple-audio/src/format.rs:37-39`, `apple/apple-audio/src/coreaudio.rs:233-243`, `AGENTS.md` invariante 6
- `talune-client/src-tauri/src/engine.rs:88-288`, `src-tauri/src/lib.rs:12-21`, `src-tauri/src/commands/mod.rs:107-111`, `src/lib/ipc/types.ts:25-30`, `docs/status.md:73-76`
- `talune-client/docs/specs/2026-11-05-player-fronteira-consolidada.md` integral, mais os três originais para detalhe
- `docs/adr/0003-wire-and-artifact-versioning.md`, `docs/adr/0004-domain-dispatch-and-composition-root.md`
