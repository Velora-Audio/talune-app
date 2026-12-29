# Task 2 — Governador ligado à capa fullscreen: relatório

Status: DONE. Commit `9dcd301` — `feat(video): capa animada fullscreen adapta a qualidade ao que a máquina aguenta` (2 ficheiros, +159/−11).

NOTA: o caminho pedido (`.../reports/task-2-report.md`) é só-leitura a partir deste sandbox (Read-only file system); o relatório integral ficou aqui, no raiz do worktree.

## O que mudou

`crates/app/src/video_cover.rs`:

- `CoverStream` mede cada `proximo_quadro` (`Instant` ao redor da chamada, na thread que descodifica — hoje a de fundo do `CoverPlayer`) e acumula em `decodes: Vec<Duration>`; `take_decode_samples()` recolhe o lote.
- `CoverPlayer` ganha `governador: Governor` (criado em `new(stream, tier)` com o fps do stream) e `take_decision(&mut self) -> Option<Decision>`: drena as amostras, observa uma a uma e devolve a mais grave do lote (`GiveUp > StepDown > Keep`; `None` sem amostras). A gravidade máxima (e não a última) importa porque o governador zera a sequência lenta ao disparar — um `StepDown` no meio do lote seria engolido pelos `Keeps` seguintes (foi o que quebrou a primeira versão do teste lento; diagnosticado por instrumentação temporária, já removida).
- Perf: removido o `cover perf` verboso (decode+rgba a cada 30 quadros); fica uma linha `target: "talune_app::perf"` a cada 120 quadros só com o decode. Não havia comentários `TESTE` em `video_cover.rs` nem em `shell/mod.rs` (grep em `crates/app/src` retorna vazio) — nada a remover aí.
- Testes novos: `player_reports_stepdown_when_decode_is_slow` (fake dorme 80 ms/quadro a 30 fps; `tick()` + `take_decision()` até `StepDown`, teto 5 s — passa em ~2,5 s) e `player_keeps_when_fast` (rápido por 500 ms, nunca `StepDown`/`GiveUp`).

`crates/app/src/shell/mod.rs` (só o permitido: estado novo, `refresh_cover_loop`, `spawn_cover_timer`, superfície/URL):

- Campos novos: `cover_tier: usize` e `cover_np_static: bool` (desistência da sessão).
- Arranque: `cover_tier = start_tier(false, load_tier(&dirs.cache))`. Sobre o adaptador de programa: procurei de onde a shell poderia ler o tipo do adaptador wgpu — `grep` por `wgpu|adapter|Adapter` em `crates/app/src` só acha comentários (`gpu.rs` fala da ordem discreta→integrada dentro do toolkit e de `DRI_PRIME`); nenhum handle de adaptador chega à `Shell` (o contexto wgpu mora no toolkit vendorizado e não há `vendor/` neste checkout para consultar). Logo `software_adapter = false` sempre; o nível inicial vem do disco quando válido, senão 0. Decisão documentada também em comentário no `Shell::new`.
- `wanted_cover_url`: `NowPlaying` usa `LADDER[cover_tier]` (limitado) e volta `None` com `cover_np_static`; `Detail`/`Player` inalterados. `cover_frame` segue a capa fixa sozinho, pois a URL querida `None` deixa de casar com a do stream.
- `spawn_cover_timer`: após o `tick`, `take_decision()`; só age no `NowPlaying`. `StepDown` → `cover_tier + 1` (limitado), `save_tier` no `dirs.cache`, `refresh_cover_loop` (a URL muda de tamanho, então recarrega). `GiveUp` → `cover_np_static = true` + `refresh_cover_loop` (aposenta o loop).
- `CoverPlayer::new(stream, shell.cover_tier)` no único ponto de construção.

## Comandos e resultados

- RED: `cargo test -p talune-app video_cover` — falha de compilação nos testes novos (`new` com 1 arg, sem `take_decision`). Nota: `nix develop -c cargo ...` não roda neste sandbox (o fetcher do nix falha com `Read-only file system` no lock de `/home/gusmunix/.cache/nix`); usei `cargo` direto em todas as etapas.
- Iteração: primeira versão parcial (16/17); o teste lento estourou os 5 s porque o `StepDown` caía no meio do lote e voltava `Keep` — corrigido com a regra da máxima gravidade.
- GREEN: `cargo test -p talune-app video_cover` → 17 passed; suite cheia `cargo test -p talune-app` → 173 + 2 passed, 0 failed.
- `cargo fmt --check -p talune-app` → OK.
- `cargo clippy -p talune-app --all-targets`: minhas linhas limpas (corrigi 2 avisos meus: `question_mark` e `manual_is_multiple_of`). Restam só pré-existentes, confirmados intocados e presentes no HEAD: `collapsible if` no `tick` e `tier/pixels/show_all_frames never used` em `video_quality.rs` (ficheiro da Task 1, não tocado).

## Auto-revisão e preocupações

- O nível do governador interno acompanha o `cover_tier` da shell (ambos nascem iguais e sobem 1 por `StepDown`); no piso, o governador devolve `GiveUp`, então a shell nunca recebe `StepDown` sem efeito.
- Decisões de streams de `Detail`/`Player` são ignoradas de propósito (guarda `no_np`) — rebaixar o fullscreen por lentidão do detail seria efeito colateral errado.
- Concorrência: amostras sob o `Mutex` do stream; `take_decision` bloqueia no máximo uma rodada de fundo. Teste lento passa em ~2,5 s, com folga no teto de 5 s, mas em máquina muito carregada a margem encolhe (30 amostras × 80 ms = 2,4 s de piso teórico).
- Sem testes novos para a shell (sem harness de `Context` no âmbito da tarefa); o caminho `StepDown → save_tier → refresh` segue o padrão já usado no timer.

## Fix round (resposta à revisão r0)

- O ficheiro de revisão `reviews/task-2-r0.md` não existe (diretório `reviews/` vazio); a saída da suite do orquestrador (`reports/task-2-suite-r0.txt`) regista 173 + 2 passed, 0 failed. Sem itens Critical/Important/❌/NOT ADDRESSED para corrigir.
- Sem alterações de código nesta ronda (nada a comitar além do `9dcd301` já entregue): re-corri a cobertura e os portões. `cargo test -p talune-app` → 173 + 2 passed, 0 failed. `cargo fmt --check -p talune-app` → OK. `cargo clippy -p talune-app --all-targets` → só os 3 avisos pré-existentes já documentados acima (linhas 522/523 do `tick`, intocadas, e `video_quality.rs:82`, ficheiro da Task 1).
- Apêndice escrito no relatório do worktree porque o caminho pedido em `reports/` segue só-leitura a partir deste sandbox.
