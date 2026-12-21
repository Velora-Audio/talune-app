# Metas

Objetivo: cliente multiplataforma correto, auditável e mais forte que as
referências externas. Não basta tocar áudio: precisa ser honesto, seguro,
testável e previsível em Windows, macOS, iOS, Android e TV.

Este arquivo é a fila de trabalho. O mapa de donos e funções está em
[`project-map.json`](project-map.json). O catálogo de referências está em
`labs/refs/refs.json` e nunca entra no produto por cópia.

> Estado 2026-11-26: o produto vive no monorepo. Onde este arquivo citar
> `talune-protocol`, `talune-core`, `talune-audio`, `talune-client` ou
> `talune-design`, leia `protocol/`, `core/`, `audio/`, `client/` e `design/`.
> A fonte de topologia é o [ADR 0006](docs/adr/0006-monorepo-um-repositorio-uma-tag.md).

## 1. Regras de camada

| Camada | Dono | Não pode ter |
| --- | --- | --- |
| Contrato | `protocol/` | regra de negócio, áudio, UI |
| Core | `core/` | UI, janela, device, ciclo de vida de app |
| Áudio | `audio/` | catálogo, auth, UI, regra de biblioteca |
| Shell | `client/src-tauri` | implementação de catálogo, auth, fila, decode e regra de negócio; o composition root só injeta dispatch e áudio |
| UI | `client/src` | token, URL assinada, decode, device, segredo |
| Design | `design/` | código de produto |

Regra: se precisa de device, driver, janela ou permissão de sistema, não é core.
O core hospeda dois crates de engine. `talune-engine-pipe` é a exceção: fica
isolado, gated por alvo e sem depender de `talune-api` nem de `talune-player`.
`talune-engine-dispatch` não é exceção: é portátil por natureza, roda nos cinco
alvos e depende só do contrato e dos crates de domínio do core. Se precisa de
token ou URL assinada, não é UI.

As antigas plataformas nativas foram aposentadas e não fazem parte do workspace.

## 2. Programa Talune Client 0.1 — fases 0 a 7

Stack: Svelte 5 com runes, Vite SPA e Tauri 2. Cinco alvos no 0.1: Windows 11,
macOS 13+, Android, iOS 16.4+ e Android TV.

| Fase | Entrega | Gate | Rollback |
| --- | --- | --- | --- |
| **0 — Verdade** | ADR Tauri/Svelte revogando os ADR 0004/0006; ADR 0002 de topologia; `AGENTS.md`, `GOALS.md` e `project-map.json` atualizados; baseline `fmt/clippy/test`; censo do app antigo | ADRs aceitos, mapa com `talune-client` e `talune-audio`, baseline verde | reverter docs |
| **1 — Áudio** | `talune-core`: `talune-engine-pipe`; `talune-audio`: `sidecar`, `secret`, `apple-audio`; extração move-only; `FakeDaemon` e fixtures 1.12 | testes idênticos antes/depois; pipe/DACL/DPAPI round-trip; áudio 10 min | tag pré-movimento; `app/` intacto |
| **2 — Design** | `gen_css.py`, `tokens.css`, `fonts.css`, correções de a11y, congelamento dos geradores nativos, contrato web | CSS determinístico; contrastes no alvo; fontes commitadas | geradores antigos preservados |
| **3 — Shell** | Scaffold Tauri 2 + Svelte 5, capabilities, CSP, comandos com backend fake, tokens e i18n | `tauri dev` offline; zero segredo no WebView; CSP sem wildcard | nada em produção |
| **4 — Fatias** | auth, home, busca, biblioteca, detalhe, fila/playback e settings; paridade pelo `port-contract` | checklist por tela e matriz de áudio | feature flag por rota |
| **5 — Atmosfera e SO** | Mica/glass, accent do sistema, title bar, tray, single-instance, global shortcuts e media keys | fallback sem Mica; contraste preservado | `--tl-atmosphere: none` |
| **6 — Empacotamento** | NSIS/MSI, `.dmg` assinado, notarização, updater com chave, migração de `settings.json`, piloto | instalar, desinstalar, atualizar e rollback testados | app antigo com app id separado por 1 release |
| **7 — Mobile/TV** | Android Media3 + MediaSession; iOS background + Now Playing; leanback/D-pad | toca em background; foco navegável | alvo sai do 0.1 por decisão explícita |

Ordem dentro do 0.1: Windows, macOS, Android, iOS e Android TV. Windows
primeiro porque é o único alvo com áudio testável hoje; TV por último porque
depende da UI estabilizada.

Spikes bloqueantes: S1 (MSVC), S2 (WebView2), S3 (sidecar em `Program Files`),
S4 (IPC sob carga), S5 (CoreAudio com WebView ocupado), S6 (lista de 5 mil
itens), S7 (zero token no WebView), S8 (D-pad), S9 (Media3 em background) e S10
(`AVAudioSession` + Now Playing). Falha em S1 bloqueia o build Windows; falha em
S8, S9 ou S10 tira o alvo do 0.1 por decisão explícita.

## 3. Fila de estabilização do backend

### B0 — Limpeza e verdade

- `win.rs`, `player.rs`, `mac.rs` e `taluned` estão fora do Git do core.
- BOM e mojibake corrigidos em `talune-playback/src/lib.rs`.
- Menções a apps de terceiros removidas das specs públicas.
- Manter `taluned-win` compilado no `talune-client` quando o composition root entrar.
- `project-map.json` é atualizado no mesmo commit de mudança estrutural.

Saída: core sem código morto, sem texto corrompido e sem dependência de
plataforma.

### B1 — Conformidade bloqueante

1. `OLD_AES` removido; manifesto cifrado ou protegido recusa com erro tipado.
2. `desktop_session` fora do binário padrão; feature desligada por padrão.
3. Cache de áudio decifrado: documentar o risco ou remover o plaintext.
4. `QueueState` sem nome de device.
5. Recusar `PREVIEW` antes de gravar cache.
6. Usar a qualidade devolvida pela API na chave de cache.
7. Vazar segredo: nenhum token/JWT/URL assinada em log, erro ou argv.

Saída: nenhum invariante do `AGENTS.md` violado.

### B2 — Correção de áudio e cache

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

### B3 — Auth e sessão

1. `SecretStore` real: DPAPI, Keychain, Keystore.
2. PKCE público sem `client_secret` no core.
3. Store atômico com permissão restrita e sem `.tmp` residual.
4. Refresh com lock, single-flight, retry 429/5xx e `invalid_grant` claro.
5. Callback loopback com timeout, host resolvido e `state` validado antes de
   responder.
6. JWT legado com `iss`/`aud`/`cid`/`uid` validados.
7. Testes de auth, store, refresh concorrente e callback inválido.

Saída: sessão estável, sem segredo no binário e sem corrida de refresh.

### B4 — Biblioteca, fila e contrato

1. Core consumir `talune-protocol`; remover JSON literal do engine.
2. `queue.get/set`, `track`, `radio`, `mix`, `library.sync`, `settings.*`.
3. Paginação de favoritos sem perder itens; labels sem starvation.
4. Migração SQLite em transação e com checagem de coluna.
5. Qualidade de download pela chave `{id}-{quality}`, não pela extensão.
6. Shuffle com PRNG fixo e contrato cross-platform.
7. CLI: `--seconds`, `exclusive`, erros e handshake sem JSON manual.

Saída: contrato único, fila reproduzível e biblioteca íntegra.

### B5 — Plataformas

- Windows: engine consumindo contrato, sidecar no bundle e MSVC.
- Windows (futuro): em shared, ler o formato do mixer do WASAPI (taxa e
  profundidade reais do dispositivo) em `talune-audio` e publicá-lo no `output`
  do wire, para o selo mostrar o que o DAC recebe. Em exclusivo o formato
  negociado já vale. Antes disso, corrigir `bit_perfect` para comparar formato.
- macOS: CoreAudio compilando e hog mode validado.
- iOS: `AVAudioSession` e Now Playing no shell Tauri.
- Android/TV: Media3 e `MediaSessionService` em foreground.
- Linux: ALSA/PipeWire quando houver primeira fatia.

Saída: mesma conta, biblioteca e fila em todas as plataformas.

## 4. Quem recebe o quê

| Recurso | Core | Áudio | Cliente | Design |
| --- | --- | --- | --- | --- |
| Auth PKCE / token model | sim | consome | consome | não |
| SecretStore | trait | DPAPI/Keychain | Keystore | não |
| Catálogo / busca | sim | consome | consome | não |
| SQLite / fila | sim | consome | consome | não |
| Decode FLAC/AAC-LC | sim | consome | consome | não |
| HE-AAC/LOW | política | decoder nativo | consome | não |
| Transporte do engine | sim | não | consome | não |
| Supervisor do sidecar | sim | não | não | não |
| WASAPI / bit-perfect | não | sim | não | não |
| CoreAudio / hog mode | não | sim | não | não |
| Media3 / USB audio | não | não | sim | não |
| Comandos e eventos Tauri | não | não | sim | não |
| UI / tray / media keys | não | não | sim | tokens |
| Tokens visuais | não | não | consome | fonte |

## 5. Critérios de superioridade

- Bit-perfect verificável, não marketing.
- Nenhum resample silencioso; fallback shared visível.
- HE-AAC honesto: suporta ou recusa.
- Gapless auditável em álbum contínuo.
- Sessão sobrevive a refresh, rede e app fechado.
- Fila reproduzível por seed em qualquer plataforma.
- Zero segredo em log, fixture, cache, WebView ou binário.
- Contrato versionado e testado por fixtures.
- UX consistente com o sistema em cada alvo, com WebView do sistema e sem
  runtime embutido.
- Custo de memória limitado por streaming/ring buffer.

## 6. Ordem de execução

1. Fase 0 do cliente: verdade, ADR e mapa.
2. B0 a B2 do backend, em paralelo à fase 1.
3. Fase 1: extração para `talune-audio` e transporte no core.
4. Fase 2: contrato CSS e correções de acessibilidade.
5. Fase 3: scaffold do shell.
6. Fase 4: fatias de UI com paridade.
7. Fase 5: atmosfera e integração com o sistema.
8. Fase 6: empacotamento e updater.
9. Fase 7: mobile e TV.

## 7. Política de referências

- Implementar primeiro; ler referência depois, para comparar sem viés.
- Código permissivo: estudar e reimplementar; dependência só via upstream com
  licença revisada.
- GPL/LGPL: comportamento e medição apenas; nunca copiar ou linkar.
- Nenhum nome de app de terceiro em spec pública.
- Nenhum asset, fonte, layout ou credencial de terceiro.
- Toda conclusão de referência vira spec nossa, escrita do zero.

## 8. Progresso em 2026-11-08

Concluído:

- protocolo evoluído até a wire `1.16` (crate `0.14.0`, 41 métodos, 12 eventos);
- `talune-engine-pipe` e `talune-engine-dispatch` implementados e testados no
  `talune-core`;
- composition roots ativos no `talune-client`: `taluned-win` (Windows, named pipe
  + WASAPI + DPAPI) e `MacEngine` (macOS, in-process + CoreAudio);
- `win.rs`, `player.rs`, `mac.rs` e `taluned` fora do Git do core;
- BOM e mojibake corrigidos no decode;
- menções a apps de terceiros removidas das specs públicas;
- `PREVIEW` recusado e qualidade devolvida usada na chave de cache;
- cache consultado antes de `playbackinfo`; faixa em cache não chama API;
- faixa criptografada recusada antes do download (`OLD_AES` removido);
- MIME DASH exato, `$Time$`, `BaseURL`, `$RepresentationID$`, `$Bandwidth$` e
  `SegmentList` no parser DASH;
- streaming DASH em produção (`StreamSource` + `SegmentFetcher` + `PcmDecoder` em
  thread dedicada + ring PCM de 3 s + `PartWriter` `.part` → `.m4a` + `FileSource`);
- HE-AAC v1/v2 com SBR/PS via `rusty_aac` e pacotes AAC corrompidos ignorados sem
  abortar a faixa;
- trim gapless por `edts/elst`, `iTunSMPB` e duração por fragmentos `moof/trun`
  em fMP4 no cache;
- rename de cache e token sem `remove_file` prévio e limpeza de `.part` órfãos;
- callback OAuth com timeout, loopback por endereço e `state` validado antes do
  200; login externo PKCE e login embutido no shell Tauri;
- `QueueState` sem nome de device e shuffle determinístico com `StdRng`;
- comandos de transporte do `Player` síncronos (sem corrida de snapshot no
  play/pause/seek/repeat/mute/volume/quality);
- fatias de UI no `talune-client`: Home com abas (`For you`, `Editorial`,
  `Uploads`), Detalhe (`álbum`, `artista`, `playlist` com seleção por `?faixa=`),
  Busca (`Artistas`, `Álbuns`, `Playlists`, `Faixas`), Auth, Biblioteca (embaralhar)
  e Configurações;
- barra do player com folha modal de qualidade por faixa (`FolhaQualidade`),
  volume horizontal inline com espaço ou modal vertical com animação WAAPI, e
  links diretos de título da faixa e artista;
- ADR 0001 a 0005 aceitos e aplicados.

Continua aberto:

- `desktop_session` atrás de feature desligada;
- cache decifrado plaintext (documentar risco ou cifrar) e expurgo único de
  previews legados;
- streaming progressivo de BTS por HTTP Range (hoje BTS usa fallback `Buffered`);
- `queue.shuffle` com `scope` (`tracks`/`favorites`/`albums`/`artists`/`playlists`)
  no despacho do core;
- painel de fila, seletor de dispositivos e letra na barra do player;
- tela completa de Biblioteca (listagem paginada por aba com filtros);
- Explorar além da hub de descoberta: pílulas de gênero, humor e década, seção
  de HiRes/Masters e "Ver tudo" por seção dependem de incremento de contrato
  (item de link de página, método de leitura de página com allowlist e seção de
  tier no core);
- `bit_perfect` comparando formato negociado em WASAPI shared/exclusive e
  validação em hardware macOS;
- spikes de empacotamento e mobile/TV (S1, S3, S5, S8, S9, S10).

## 9. Definição de pronto

- `cargo fmt`, `clippy -D warnings` e `test` verdes em core, protocolo, áudio e
  shell.
- `svelte-check` e `vitest` verdes no cliente.
- `taluned-win` compila em release com MSVC.
- Nenhum invariante violado.
- `project-map.json` atualizado.
- Spec e status atualizados.
- Nenhum segredo, GPL ou texto corrompido.
- Instalador Windows e `.dmg` assinados, com atualização e rollback testados.
- Login, catálogo, busca, biblioteca, fila e playback com paridade.
- Áudio shared, exclusive e bit-perfect validados; troca de device sem
  reiniciar a UI.
- Nenhum token, JWT ou URL assinada no WebView, disco ou log.
- Contraste maior ou igual a 4.5 em texto, 3 em limite de campo e foco visível.
