# Metas do backend

Objetivo: backend multiplataforma correto, auditável e mais forte que as
referências externas. Não basta tocar áudio: precisa ser honesto, seguro,
testável e previsível em Windows, macOS, iOS, Android e TV.

Este arquivo é a fila de trabalho. O mapa de donos e funções está em
[`project-map.json`](project-map.json). O catálogo de referências está em
`lab/refs/catalog.json` e nunca entra no produto por cópia.

## 1. Regras de camada

| Camada | Dono | Não pode ter |
| --- | --- | --- |
| Contrato | `talune-protocol` | regra de negócio, áudio, UI |
| Core | `talune-core` | UI, janela, device, ciclo de vida de app |
| Engine Windows | `talune-windows/engine` | catálogo, auth, UI |
| Apple | `talune-apple/native` + apps | catálogo, auth, regra de biblioteca |
| Android/TV | `talune-android/playback` + apps | catálogo, auth, UI no core |
| Design | `talune-design` | código de produto |
| Cliente | app da plataforma | token, URL assinada, decode, device |

Regra: se precisa de device, driver, janela, permissão de sistema ou ciclo de
vida, não é core.

## 2. Metas por fase

### Fase 0 — Limpeza e verdade

- Remover `win.rs`, `player.rs`, `mac.rs` e `taluned` do Git do core.
- Corrigir BOM e mojibake em `talune-playback/src/lib.rs`.
- Remover menção a apps de terceiros de specs públicas.
- Manter `taluned-win` compilado para teste.
- Atualizar `project-map.json` no mesmo commit de mudança estrutural.

Saída: core sem código morto, sem texto corrompido e sem dependência de
plataforma.

### Fase 1 — Conformidade bloqueante

1. `OLD_AES` só com opt-in explícito; nunca no caminho padrão.
2. `desktop_session` fora do binário padrão; feature desligada por padrão.
3. Cache de áudio decifrado: documentar o risco ou remover o plaintext.
4. `QueueState` sem nome de device.
5. Recusar `PREVIEW` antes de gravar cache.
6. Usar a qualidade devolvida pela API na chave de cache.
7. Vazar segredo: nenhum token/JWT/URL assinada em log, erro ou argv.

Saída: nenhum invariante do `AGENTS.md` violado.

### Fase 2 — Correção de áudio e cache

1. DASH: escolher uma Representation de áudio; tratar `$Number%0Nd$`,
   `$Time$`, `BaseURL` e `&amp;`.
2. Um packet AAC corrompido não pode matar a faixa inteira.
3. `decode_cached` só apaga cache em erro de formato, não em erro transitório.
4. Cache atômico: sem `remove_file` antes do rename; limpar `.part` antigos.
5. Streaming por range e ring buffer; fim do PCM full-file em RAM.
6. Gapless AAC: edit list/trim de priming e padding.
7. HE-AAC/LOW: recusar com erro claro ou usar decoder da plataforma.
8. `AssetPresentation`, `audio_quality` e MIME exatos no roteamento.

Saída: álbum contínuo sem gap, LOW honesto, memória limitada.

### Fase 3 — Auth e sessão

1. `SecretStore` real: DPAPI, Keychain, Keystore.
2. PKCE público sem `client_secret` no core.
3. Store atômico com permissão restrita e sem `.tmp` residual.
4. Refresh com lock, single-flight, retry 429/5xx e `invalid_grant` claro.
5. Callback loopback com timeout, host resolvido e `state` validado antes de
   responder.
6. JWT legado com `iss`/`aud`/`cid`/`uid` validados.
7. Testes de auth, store, refresh concorrente e callback inválido.

Saída: sessão estável, sem segredo no binário e sem corrida de refresh.

### Fase 4 — Biblioteca, fila e contrato

1. Core consumir `talune-protocol`; remover JSON literal do engine.
2. `queue.get/set`, `track`, `radio`, `mix`, `library.sync`, `settings.*`.
3. Paginação de favoritos sem perder itens; labels sem starvation.
4. Migração SQLite em transação e com checagem de coluna.
5. Qualidade de download pela chave `{id}-{quality}`, não pela extensão.
6. Shuffle com PRNG fixo e contrato cross-platform.
7. CLI: `--seconds`, `exclusive`, erros e handshake sem JSON manual.

Saída: contrato único, fila reproduzível e biblioteca íntegra.

### Fase 5 — Plataformas

- Windows: engine consumindo contrato, cliente C# mínimo, MSIX.
- macOS: CoreAudio compilando e hog mode validado.
- iOS: AVPlayer no app; sem daemon.
- Android/TV: `TalunePlaybackService` com Media3 e USB audio opcional.
- Linux: ALSA/PipeWire quando houver primeira fatia.

Saída: mesma conta, biblioteca e fila em todas as plataformas.

## 3. Quem recebe o quê

| Recurso | Core | Windows engine | Apple | Android | Design |
| --- | --- | --- | --- | --- | --- |
| Auth PKCE / token model | sim | consome | consome | consome | não |
| SecretStore | trait | DPAPI | Keychain | Keystore | não |
| Catálogo / busca | sim | consome | consome | consome | não |
| SQLite / fila | sim | consome | consome | consome | não |
| Decode FLAC/AAC-LC | sim | consome | consome | consome | não |
| HE-AAC/LOW | política | decoder nativo | decoder nativo | decoder nativo | não |
| WASAPI / bit-perfect | não | sim | não | não | não |
| CoreAudio / hog mode | não | não | sim | não | não |
| Media3 / USB audio | não | não | não | sim | não |
| UI / tray / media keys | não | app | app | app | tokens |
| Tokens visuais | não | gera | gera | gera | fonte |

## 4. Critérios de superioridade

- Bit-perfect verificável, não marketing.
- Nenhum resample silencioso; fallback shared visível.
- HE-AAC honesto: suporta ou recusa.
- Gapless auditável em álbum contínuo.
- Sessão sobrevive a refresh, rede e app fechado.
- Fila reproduzível por seed em qualquer plataforma.
- Zero segredo em log, fixture, cache ou binário.
- Contrato versionado e testado por fixtures.
- UX nativa em cada plataforma, sem webview.
- Custo de memória limitado por streaming/ring buffer.

## 5. Ordem de execução

1. Fase 0.
2. Itens 1–2 de conformidade e 5–6 de áudio.
3. Bugs 7–9, 11 e 13–16.
4. Auth 3–6.
5. Biblioteca/fila 18–21.
6. Streaming, gapless e HE-AAC.
7. FFI e apps.

## 6. Política de referências

- Implementar primeiro; ler referência depois, para comparar sem viés.
- Código permissivo: estudar e reimplementar; dependência só via upstream com
  licença revisada.
- GPL/LGPL: comportamento e medição apenas; nunca copiar ou linkar.
- Nenhum nome de app de terceiro em spec pública.
- Nenhum asset, fonte, layout ou credencial de terceiro.
- Toda conclusão de referência vira spec nossa, escrita do zero.

## 7. Progresso em 2026-10-28

Concluído:

- engine Windows em `talune-windows/engine` com `taluned-win`;
- CoreAudio em `talune-apple/native`;
- `win.rs`, `player.rs`, `mac.rs` e `taluned` fora do Git do core;
- BOM e mojibake corrigidos no decode;
- menções a apps de terceiros removidas das specs públicas;
- `PREVIEW` recusado e qualidade devolvida usada na chave de cache;
- cache consultado antes de `playbackinfo`; faixa em cache não chama API;
- faixa criptografada recusada antes do download quando legado está off;
- MIME DASH exato e escape XML no parser;
- rename de cache e token sem `remove_file` prévio;
- callback OAuth com timeout, loopback por endereço, `[::1]`, `localhost` em
  `127.0.0.1` e `state` antes do 200;
- `QueueState` sem nome de device;
- `OLD_AES` opt-in (`prepare_legacy`/`TALUNE_LEGACY=1`);
- 28 testes verdes no core;
- `taluned-win.exe` release compilado;
- `talune.exe` release compilado.

Continua aberto:

- `desktop_session` atrás de feature desligada;
- cache antigo pode conter preview gravado antes da checagem; limpar uma vez
  após atualizar;
- cache decifrado plaintext;
- DASH multi-Representation/`$Time$`/`BaseURL`;
- packet AAC corrompido não abortar a faixa;
- `.part` antigo;
- PRNG fixo do shuffle;
- handshake/JSON do engine via `talune-protocol`;
- streaming/ring buffer, gapless AAC e decisão HE-AAC.

## 8. Definição de pronto

- `cargo fmt`, `clippy -D warnings` e `test` verdes em core e engine.
- `taluned-win` compila em release.
- Nenhum invariante violado.
- `project-map.json` atualizado.
- Spec e status atualizados.
- Nenhum segredo, GPL ou texto corrompido.
