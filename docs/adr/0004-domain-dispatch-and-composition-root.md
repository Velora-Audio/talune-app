# ADR 0004 — Despacho de domínio portátil e composition root por alvo

Status: aceito em 2026-11-04.

Complementa o ADR 0001 (cliente Svelte 5 + Tauri 2), o ADR 0002 (topologia de
repositórios) e o ADR 0003 (versões). Os três continuam válidos. Preenche a
lacuna que o ADR 0002 deixou entre `talune-engine-pipe` e `talune-audio`: onde
mora o despacho de domínio do engine.

## Contexto

O ADR 0002 separou transporte, áudio e cliente, e o despacho de domínio —
`status` para `player.snapshot()`, `play` para `PlayRequest`, `queue.get` para a
fila — não coube nas três caixas. O código é portátil, mas está no arquivado
`talune-windows`, num crate que linka core e áudio: a topologia recusada.

### Fatos verificados

- `talune-audio/Cargo.toml:1-4` não inclui `talune-core` nem `talune-protocol`;
  nenhum manifesto do repo declara os dois, e `talune-core/Cargo.toml:3-10` não
  declara `talune-audio`. As árvores são disjuntas.
- `talune-audio/AGENTS.md:8-13` limita o repo a código que chama API de SO;
  `:15-22` exclui catálogo, auth, fila, decode, contrato e cliente do pipe;
  `:26` proíbe depender de `talune-protocol` e `talune-core`. O ADR 0002:37-39
  mantém o áudio só com API de SO; `:103` mantém o pipe sem domínio.
- `talune-windows/engine/Cargo.toml:18-22` depende de `talune-api`,
  `talune-library`, `talune-playback`, `talune-player` e `talune-protocol`; o
  `[[bin]]` `taluned-win` está em `:8-10`.
- `talune-windows/engine/src/main.rs:438-446`: `dispatch` responde
  `methods::STATUS` com `daemon.player.snapshot()`.
- `talune-apple/native/Cargo.toml:10-11` e `src/lib.rs:9-12` mostram o mesmo
  papel no Apple: o nativo linka `talune-player` e `talune-protocol` e monta o
  `Player` sobre CoreAudio. O composition root existia nos dois repos arquivados.
- `talune-audio/docs/route.md:77-78` manda ligar o despacho na porta
  `SnapshotSource`; `:118-119` diz que o servidor não interpreta `state` nem
  método de domínio. `server.rs:170-179` recusa todo método fora de `session.*`,
  e `state.rs:3-7` define `Snapshot { status, queue }`; `:25-27` define
  `SnapshotSource` com um método.
- `talune-engine-pipe/Cargo.toml:8-12` depende só de `serde_json`,
  `talune-protocol`, `thiserror` e `tokio`; `supervisor.rs:9` fixa
  `taluned-win.exe`.
- `talune-protocol/src/lib.rs:265` define `methods::STATUS` e `:1320-1354`
  define `StatusSnapshot`; `talune-core/crates/talune-player/src/player.rs:244`
  devolve esse tipo; a spec de sessão
  (`2026-11-04-engine-pipe-session-protocol.md:152-154`) define `state` como
  `{status, queue}`, com `status` igual ao resultado do método.
- `talune-core/docs/route.md:93` e `docs/status.md:207-208` ainda dizem que o
  despacho de domínio fica no app.
- `talune-windows/engine/src/auth.rs:17-27`, `catalog.rs:15`, `library.rs:13`,
  `search.rs:39` e `queue.rs:1-6` são adaptadores de protocolo sobre o core.
  Não têm `cfg(target_os)` fora de teste: o código portátil já existe, mas está
  no repo arquivado.
- `project-map.json:4237-4248` dá `player_controller` e `ipc_server` ao áudio e
  exclui só `ui`, `catalog_rules` e `auth_rules`; `:9017-9028` dá `ipc_daemon`
  ao áudio com o símbolo `dispatch`; `:8919-8928` diz "Controller, fila e
  eventos no sidecar Windows".

## Decisão

1. Duas camadas, porque o despacho não é código de plataforma. Mapear `status`
   para `player.snapshot()` não toca sistema operacional, áudio, janela nem
   ciclo de vida. Roda igual nos cinco alvos.

2. **Camada 1 — `talune-core/crates/talune-engine-dispatch`.** Crate novo no
   core, irmão simétrico de `talune-engine-pipe`: um fala o transporte, o outro
   fala os métodos. Depende de `talune-protocol` e dos crates de domínio do
   core. Não chama API de SO: sem `cfg(target_os)`, socket, pipe, processo ou
   janela.

3. A fronteira entre os dois é o que cada um interpreta:

   | Crate | Interpreta | Não interpreta |
   | --- | --- | --- |
   | `talune-engine-dispatch` | nome de método, parâmetro, erro de protocolo, resultado e snapshot | framing, handshake, `session_id`, `seq`, assinatura de sessão, socket, processo |
   | `talune-engine-pipe` | framing, JSON Lines, handshake, correlação por `id`, timeout, reconexão, supervisão do sidecar | método de domínio, `PlayRequest`, `StatusSnapshot`, fila, catálogo, auth |

   O transporte entrega `Request` ao dispatch e recebe o resultado; o dispatch
   nunca vê `id`, socket ou sessão. Ele expõe `dispatch(&Request)` e
   `snapshot()`, que é `status` mais `queue.get`.

4. **Como o dispatch recebe o domínio: dependência direta dos crates do core.**
   O root constrói `Player`, `Catalog`, `Library`, `Auth` e passa os handles ao
   `Dispatcher`. Não há trait sobre o domínio inteiro: `SnapshotSource` existe no
   áudio porque ali a dependência é proibida, não porque porta seja o estilo da
   casa; copiá-la criaria um trait de dezenas de métodos. As portas que bastam já
   existem no core, `Output`/`OutputFactory`
   (`talune-player/src/output.rs:74-98`) e `SecretStore`. `status`, `play` e
   `queue` testam com `Output` e `Resolver` falsos; catálogo, auth e biblioteca
   são provados nas specs dos crates.

5. **Camada 2 — composition root no `talune-client`.** Não escreve regra: injeta.
   No Windows é o binário `taluned-win`, target separado do shell, que liga
   dispatch, `talune-audio-sidecar` e `talune-audio-secret`, empacotado como
   sidecar. No mobile é a metade Rust do plugin (`media3`, `av-audio-session`);
   Kotlin ou Swift só toca Media3 e `AVAudioSession`.

6. O root do Windows é dono do loop de aceitação, do lock de instância, do
   encerramento, do log e do bombeamento de evento. O root de mobile decide
   quando o serviço sobe e desce; a metade nativa executa o ciclo de vida e o
   Now Playing. **Nenhum dos dois** pode conter mapeamento de método, validação
   de parâmetro, tradução de erro, catálogo, auth, fila, playback, decode,
   framing, numeração de sessão ou UI.

7. O servidor de sessão do áudio ganha uma porta local `DomainHandler` — método,
   parâmetros, resultado e código/mensagem de erro, tudo sem tipo do core — e
   continua sem interpretar domínio. O root a implementa sobre o dispatch. A
   porta `SnapshotSource` continua sendo o molde: o root a implementa
   serializando o snapshot do dispatch.

8. O binário `taluned-win` mora no `talune-client`, no workspace Rust do Tauri,
   com o mesmo nome que `supervisor.rs:9` espera. É buildado por alvo e entra
   em `externalBin`. Não mora no `talune-audio` nem no core.

9. `talune-windows/engine` fica como referência até a extração terminar. Saem
   de lá o `dispatch` de `main.rs`, os adaptadores `auth.rs`, `catalog.rs`,
   `library.rs`, `search.rs`, `queue.rs` e as funções de parâmetro; ficam no
   root `player.rs`, `session.rs`, `logging.rs` e o loop de `main.rs`. `pipe.rs`,
   `win.rs` e `secret.rs` já vivem no `talune-audio`. Não copiar o JSON literal;
   o arquivamento é inventário de outro agente.

10. A regra de corte continua valendo: ela diz onde a **regra** mora, não qual
    crate pode ser linkado. O root não é camada nova; é o ponto de montagem. Não
    abre device (áudio), não decide catálogo, auth, fila ou decode (core), não
    desenha tela. Ciclo de vida de app pertence ao cliente, e é o que o root
    exerce. O adapter entre porta de áudio e contrato já é do consumidor
    (`talune-audio/AGENTS.md:27-28`).

11. Ordem: (1) criar o crate e implementar `status` e `snapshot`, que a spec já
    define; (2) mover os adaptadores portáteis do engine, um método por vez,
    com os testes — cada família é independente e paralelizável; (3) adicionar a
    porta `DomainHandler` no áudio, outro dono, em paralelo; (4) escrever o root
    do Windows depois do scaffold do `talune-client`; (5) escrever o root de
    mobile, reusando o dispatch; (6) arquivar o engine pelo inventário. A matriz
    de cinco alvos no CI do core é pré-requisito; hoje cobre ubuntu e windows
    (ADR 0002:109-110).

## Consequências

Positivas:

- Existe uma implementação só do mapeamento; o `FakeDaemon` deixa de ser a
  segunda cópia.
- O despacho roda nos cinco alvos, inclusive onde não há daemon.
- O áudio continua sem conhecer contrato e core.
- O root fica pequeno e sem regra; Windows e mobile diferem em forma, não em
  comportamento.

Negativas, aceitas:

- O `talune-client` deixa de ser só shell e UI: o gate dele passa a compilar
  core e áudio, e fica mais lento. É custo declarado, não efeito colateral.
- O core ganha mais uma crate que depende de quase todo o workspace; um bump de
  domínio bumpa o dispatch junto.
- A portabilidade do dispatch é a do core: enquanto `talune-api` abrir browser
  e loopback no core, o dispatch herda a dívida.
- O servidor de sessão do áudio precisa de uma porta nova, em outro repositório.

## Alternativas rejeitadas

- **Despacho num crate do core que dependa de `talune-audio-sidecar`.** Leva API
  de SO ao núcleo e mata a portabilidade que o ADR 0002 protege.
- **Despacho dentro de `talune-audio`.** Viola cinco regras escritas:
  `talune-audio/AGENTS.md:8-13`, `:17`, `:22`, `:26` e ADR 0002:37-39. O áudio
  passaria a depender do contrato para interpretar método.
- **Repo novo `talune-engine`.** Duplica release para hospedar, só no Windows,
  um papel que o cliente já exerce nos outros quatro alvos.
- **Despachar duas vezes.** É o modo de falha do `FakeDaemon`: duas cópias do
  mesmo mapeamento divergem em silêncio.

## Gatilho de reversão

- Se o dispatch precisar de device, janela, processo, permissão ou
  `cfg(target_os)`, ele deixa de ser portátil e volta para o root por ADR novo.
- Se o mobile não puder linkar o core no processo, o dispatch continua e o root
  vira hospedeiro de IPC; não se cria fork do mapeamento.
- Se o Windows voltar a rodar tudo em processo (reversão do ADR 0016 do core),
  só o root muda; o dispatch fica.

## ADRs anteriores

| ADR | Efeito |
| --- | --- |
| 0001 — Cliente Svelte 5 com Tauri 2 (`docs/adr/0001-tauri-svelte-client-stack.md`) | continua; o item 4 vale para a camada de comando, e o root é target separado dela |
| 0002 — Topologia de repositórios (`docs/adr/0002-repository-topology-core-audio-client.md`) | continua; a decisão 3 fica intacta e a lacuna do despacho é preenchida |
| 0003 — Wire e artefato (`docs/adr/0003-wire-and-artifact-versioning.md`) | continua; o crate novo segue a versão de artefato do core e não muda a wire |
| 0016 — Transporte por plataforma (`talune-core/docs/adr/0016-transport-per-platform.md`) | emenda necessária: mobile segue in-process; este caminho usa o shell Tauri e o plugin, sem UniFFI |

## Pendências

- Corrigir `talune-audio/docs/route.md:77-78`: o despacho é injetado, não
  implementado no áudio. A §7 do mesmo documento está correta. Outro repo,
  outro dono.
- Implementar `talune-engine-dispatch`, começando por `status`.
- Escrever o composition root só depois do scaffold do `talune-client`.
- Atualizar `talune-core/docs/route.md:93`, `docs/status.md:207-208` e a §10 do
  `AGENTS.md` do core quando a crate entrar. Outro repo.
- Atualizar `GOALS.md:18` e `:23-25`, que ainda descrevem o shell sem o papel de
  composition root e o core com uma exceção só de transporte.
- Ampliar o CI do core para macOS, Android e iOS antes de afirmar portabilidade,
  e extrair os adaptadores e a tabela de métodos do engine arquivado.
