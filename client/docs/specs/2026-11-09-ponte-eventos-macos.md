# Ponte de eventos do engine no macOS + desligamento limpo

Data: 2026-11-09, revista após fast-forward. Repositório: `talune-client`.
Sem método novo no contrato.

## 1. Objetivo

No macOS, a UI só recebe `talune://queue-status` após comando explícito.
Fim de faixa, avanço automático e posição não chegam sozinhos; `Cmd+Q`
não para o player (hog de device). Esta spec define a ponte contínua de
eventos no shell macOS e o desligamento limpo, sem regra de negócio no shell.

## 2. Estado atual (verificado após fast-forward)

- `Dispatcher::subscribe_events` agora existe
  (`talune-core/.../talune-engine-dispatch/src/lib.rs:224-226`): função
  síncrona que devolve `tokio::sync::broadcast::Receiver<Event>` (canal
  com capacidade 64, `lib.rs:20`); consumo com `recv().await`. `Event` é
  `{ seq?, method, params }` (`talune-protocol/src/lib.rs:210-226`).
- O canal do dispatcher emite **só** `library.recentsChanged`
  (`library::recents_event`, `library.rs:300-302`), em dois pontos:
  `observe_player_event` (`lib.rs:228-238`, via `PlayTracker::observe`
  sobre `TrackStarted`/`TrackEnded`, `library.rs:183-195`) e
  `library.recentsRemove` com `removed: true` (`lib.rs:564-575`).
- Achado: nada em produção chama `observe_player_event` — só os testes
  do core (`dispatch/tests/dispatch.rs:2654-2657`, `:2708-2727`). A ponte
  do Windows (`engine/src/root.rs:384-414`) consome só
  `player.subscribe()` e nunca alimenta o dispatcher. Ou seja, o registro
  automático de recents ao fim da faixa não dispara em nenhuma plataforma
  hoje; só o `recentsRemove` emite.
- `Player::subscribe` continua a fonte da família playback
  (`talune-player/src/player.rs:220-222`): síncrono, devolve
  `broadcast::Receiver<PlayerEvent>`, `recv().await` assíncrono.
- Windows assina `Subscription::only(["playback", "track", "position",
  "queue", "output"])` (`src-tauri/src/engine.rs:128-131`) — ainda sem
  `"library"`; o passo da Fatia 0 do plano wire 1.19 segue pendente.
  Mapeamento evento→`QueueStatus` em `apply_event`/`merge_event`
  (`src-tauri/src/engine.rs:471-508`); `LAST_STATUS`, `forward_event` e
  `ensure_event_loop` seguem `#[cfg(windows)]` (`:133-198`).
- No mac, `remember_status` e `shutdown_engine` seguem no-op
  (`src-tauri/src/engine.rs:151-161`, `:265-266`); cada comando faz
  `request("status")` + `emit` (`src-tauri/src/commands/mod.rs:617-626`).
  `install_mac_engine` no `setup` (`src-tauri/src/lib.rs:270-277`);
  `RunEvent::Exit` chama o `shutdown_engine` vazio (`:351-354`).
- `MacEngine::start` equipa dispatcher com `with_library` via
  `media::equip` (`engine/src/mac.rs:74-79`, `engine/src/media.rs:92-108`),
  então `library_path` existe no mac quando o diretório resolve.
- UI ouve `talune://queue-status` / `talune://queue-changed`
  (`src/lib/ipc/commands.ts:220-225`, `src/lib/ipc/types.ts:307-308`).

## 3. Como verificar empiricamente se a fila avança sozinha hoje

1. Tocar fila com duas faixas (preview de 30 s do tier de dev ajuda).
2. Deixar a primeira terminar sem tocar em nada. Esperado sem a ponte:
   barra e posição estagnadas.
3. Chamar `queue_status` manualmente (DevTools → `invoke`) logo após o
   fim: se voltar com a segunda faixa, o player avançou e só a UI não
   soube. Se voltar com a primeira, o avanço também quebrou.
4. Chamar `library.recents` após fim de faixa completa: sem a bomba de
   `observe_player_event` (§2), esperado vazio mesmo com `with_library`.

## 4. Comparação de abordagens

### A. Tarefa no `setup` com os dois receivers

Após `install_mac_engine`, `spawn` de tarefa que consome
`player().subscribe()` (família playback → `merge_event` existente →
`talune://queue-status` / `talune://queue-changed`) e
`dispatcher().subscribe_events()` (família library →
`talune://library-recents-changed`). `Lagged → continue`,
`Closed → fim`, espelho de `root.rs:389-393`. Para cada `PlayerEvent`,
a tarefa também chama `dispatcher.observe_player_event(&evento)` antes
de mesclar: o shell repassa o evento, o dispatcher decide (grava ou
não) e publica no próprio canal.

### B. Polling de `status` em intervalo fixo

Timer chamando `dispatch("status")` e emitindo ao mudar. Simples, mas
acorda o engine à toa, atrasa fim de faixa até o tick e cria verdade
por amostragem. Rejeitado.

### C. Só `Player::subscribe` (spec anterior)

Resolve barra e fila, mas deixa `library.recentsChanged` sem fonte no
mac — repete a lacuna de hoje. Ultrapassado pelo fast-forward.

## 5. Recomendação: A, com mapeamento compartilhado

- Assinar os dois canais: `subscribe_events` cobre a família library,
  mas **só** ela (§2) — playback continua vindo de `player.subscribe()`.
  São tipos distintos (`Event` pronto vs. `PlayerEvent` via `to_event`),
  ambos `broadcast`, ambos sync-para-assinar e async-para-consumir.
- Reutilizar `merge_event`, `apply_event`, `queue_changed_of`,
  `queue_status_of` e `remember_status`: destravar o `#[cfg(windows)]`
  de `LAST_STATUS`/`forward_event` para `any(windows, target_os =
  "macos")`; o específico de pipe fica no Windows. Sem fork (R7).
- A bomba `observe_player_event` mora na tarefa do shell nesta fatia
  por ser poucas linhas; alternativa é bomba dentro de
  `MacEngine::start` (dever do composition root pelo ADR 0004 §6) com o
  shell só emitindo — aceitar se o revisor preferir. `with_factory` não
  spawna nada, para os testes seguirem determinísticos.
- Atenção: `observe_player_event` faz I/O SQLite síncrono
  (`Library::open` + `record_play_with`, `library.rs:259-288`); chamar
  via `spawn_blocking` ou equivalente para não travar o runtime.
- O shell só repassa: sem `match` de domínio novo, sem combinar
  chamadas, sem estado além do `LAST_STATUS` (R1, R5, ADR 0005).
- `position` tem volume alto: reutilizar o throttle do Windows se
  existir; senão, emitir direto e abrir débito.

## 6. Família `library` e `talune://library-recents-changed`

- Alinhado à Fatia 0 do plano wire 1.19
  (`talune-design/docs/plans/2026-11-09-client-wire-1-19.md:96-101`):
  no Windows, `Subscription::only` ganha `"library"` (passo pendente,
  fora desta fatia); no mac, a tarefa A reemite
  `talune://library-recents-changed` com o payload do `Event` (`{}`).
- Com a bomba (§5), o fim de faixa completa passa a gravar recents no
  mac e no Windows se a mesma bomba for ligada em `spawn_bridge` —
  decidir nesta revisão se liga nos dois ou só no mac (divergência
  temporária deve constar em `route.md`).
- Só evento, sem comando novo: sem entrada em `commands.rs` nem
  capability (eventos não passam pelo teste de capabilities).

## 7. Desligamento no mac

- `shutdown_engine` no mac chama `player.stop()` de forma síncrona, como
  o root do Windows (`engine/src/root.rs:370`). `Player::stop` é
  bloqueante curto (`talune-player/src/player.rs:245-249`); chamar no
  `RunEvent::Exit` (`src-tauri/src/lib.rs:351-354`) é seguro.
- Sem Job Object e sem watchdog de pipe no mac: engine in-process morre
  com o processo; o `stop` solta o device (fim do hog).
- `TALUNE_FAKE=1` continua sem tocar em engine real.

## 8. Testes (sem rede)

- Core (pronto, citar no PR): `recents_count_completed_plays...`
  (`dispatch/tests/dispatch.rs:2643+`) cobre `observe` + evento.
- Shell (`src-tauri`): completar `merge_event` por família
  (`track.ended` com `completed: true`, `output.fallback`); teste puro
  do repasse library (`method == "library.recentsChanged"` → emit do
  evento novo), sem runtime.
- Engine (`engine/tests/mac.rs`, `with_factory` + stub, sem rede):
  `player.subscribe()` entrega `State`/`QueueChanged` após
  `play`/`next`; `dispatcher.subscribe_events()` entrega recents após
  `observe_player_event` manual (a bomba de produção não roda em
  `with_factory`).
- UI: `listen` do novo evento com `vi.mock('@tauri-apps/api/event')`,
  padrão de `src/lib/ipc/*test.ts`.
- Integração com runner macOS (bomba + `stop` no Exit), ou débito
  registrado se o CI não tiver o alvo.

## 9. Critérios de aceite

- Fim de faixa no mac atualiza barra e fila sem comando manual.
- Faixa completa aparece em `library.recents`; `recentsRemove` reemite
  o evento nas duas plataformas conforme §6.
- `Cmd+Q` com música tocando para o áudio (device liberado).
- Nenhum JSON cru no WebView; DTOs inalterados.
- `TALUNE_FAKE=1` sem regressão; gate do shell verde.
- `docs/route.md` registra ponte mac + decisão da bomba por plataforma.

## 10. Boundaries

- Sempre: repassar via `merge_event` existente; citar R1–R8 no PR;
  atualizar `route.md` e esta spec ao mudar comportamento.
- Perguntar antes: bomba no shell vs. em `MacEngine::start`; ligar a
  bomba no Windows junto; throttle de `position`; destino de `Error` /
  `DeviceLost` (evento próprio ou só `trace`).
- Nunca: regra de fila, repeat ou qualidade no shell; fork do
  mapeamento; segredo ou URL em evento, log ou fixture; `unwrap`/`panic`
  em produção; tocar `talune-core` ou `talune-protocol` nesta fatia.

## 11. Perguntas abertas

1. Bomba `observe` no shell ou em `MacEngine::start`? E liga no Windows
   junto ou o mac sai na frente?
2. `position` tem throttle no caminho Windows, ou a UI filtra?
3. `Error` e `DeviceLost` viram evento Tauri ou só `trace`?
4. CI tem runner macOS para o teste de integração, ou débito?

## 12. Decisões da execução (2026-11-09)

1. Bomba no shell, dentro da tarefa da ponte, e também no root do Windows
   (`engine/src/root.rs`) como observador único do processo; os dois lados
   gravam Recentes. `position` continua sem throttle. `Error` e `DeviceLost`
   seguem só em `trace` pela mesma lista do Windows.
2. Nenhum runner macOS no CI desta entrega: os testes de `engine/tests/mac.rs`
   rodam local e o gate foi executado em macOS arm64.
3. A família `library` no pipe do Windows não entrou: o sidecar e o
   `talune-engine-pipe` não a conhecem, e a spec a coloca na Fatia 0 do wire
   1.19. O evento é emitido no root e filtrado até lá.
