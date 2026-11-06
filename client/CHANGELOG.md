# Changelog

Todas as mudanças notáveis deste repositório. O formato segue Keep a Changelog.
A versão é a do artefato; a wire é do `talune-protocol` (ADR 0003 da raiz).

## [Unreleased]

### Added

- Barra de navegação acima do router: `BarraNav`, `BotaoHistorico`
  (`history.back`/`history.forward`), `CampoBusca` (`role="search"`, `kbd`,
  escopo estático "Tudo") e `ContaNav` (avatar ou Entrar, sem nome inferido e
  sem credencial). O envio do campo só abre `#/search`. Não chama catálogo.
- Barra do player em `src/components/player/`: `PlayerBar`, `FaixaAtual`,
  `Controles`, `Progresso`, `Volume`, `SeloQualidade` e `BotaoIcone`. Seek e
  volume usam `<input type="range">`. Controles sem contrato ficam
  `disabled` com `aria-disabled` e `title`. Sem selo, sem título inventado:
  vazio mostra "Nada tocando"; com faixa, o `trackId`.
- Comandos Tauri 1:1 com o wire já no dispatch: `queue_previous`, `queue_stop`,
  `player_seek`, `player_volume`, `queue_track`, `queue_shuffle`,
  `queue_unshuffle`, `quality_set`, `exclusive_set`, `devices_list`,
  `device_select`, `queue_get` e `queue_set`. `queue_track` devolve só o id
  pedido. `QueueStatus` ganha volume, trava, repeat, rótulo de qualidade,
  origem, erro e buffering quando o status traz o campo; ausência fica `null`.
- Classe `Tocador` em `src/lib/tocador/Tocador.svelte.ts`, com contexto, máquinas
  da fatia 1 e assinatura de `talune://queue-status`.
- Pin de `talune-protocol` no shell sobe de `0.10.0` para `0.11.0` para
  compilar contra o checkout irmão. A UI não passa a interpretar metadados.

- `src/lib/tocador/`: máquinas puras da barra (`maquinaSeek`, `geometriaSeek`,
  `maquinaVolume` com `nivelPorRoda`/`nivelPorTecla`, `ponteiro` com relógio
  monotônico, `tempo` com `m:ss`/`h:mm:ss`) mais `index.ts`, com 29 testes
  Vitest em ambiente `node` (28 casos da spec mais reexporto de
  `formatarTempoMs`). Sem componente, sem CSS, sem comando Rust.
- `src/components/Sidebar.svelte` e `Icone.svelte`: trilho lateral com marca,
  ícones, Coleção em accordion (só logada), rodapé com Entrar (só deslogada) e
  Ajustes. `stylelint.config.js` e `npm run lint:css` para o CSS global.
- `src-tauri/src/engine.rs`: comandos Tauri sobre o named pipe real do
  `taluned-win`, com timeout, erro tipado e mapeamento para DTOs sem segredo.
  Fake em memória só com `TALUNE_FAKE=1`.
- `src/lib/ipc`: wrappers tipados dos oito comandos e `onQueueStatus` para
  `talune://queue-status` emitido pelo pipe.

- `engine/taluned-win`: composition root do Windows em crate separada do shell,
  sem `tauri-build`. Liga `talune-engine-dispatch`, `talune-audio-sidecar` e
  `talune-audio-secret`: lock por primeira instância do pipe, loop de aceitação
  e encerramento limpo. Empacotamento via `externalBin` fica para frente
  própria.
- `engine/taluned-win`: `Player` real com `TidalResolver` e sessão do cofre
  DPAPI via bridge `Secret`/`String` no root. `ClosedResolver` removido; sem
  sessão válida o binário recusa subir.
- `src-tauri/tauri.conf.json` + `scripts/build-sidecar.mjs`: sidecar
  empacotado via `externalBin` (`binaries/taluned-win-<triple>.exe`, nunca
  commitado), `tauri build` gera exe + MSI + NSIS em GNU.
- `engine/src/mac.rs`: composition root macOS in-process (`MacEngine`,
  `CoreAudioPort`), sem pipe/daemon/spawn; validação em hardware pendente.
  `apple/secret` (Keychain) ainda não consumido pelo shell.
- `src/styles/`: base CSS em camadas (`@layer tokens, base, utilities`) com
  import único em `main.ts`. `tokens.css` e `fonts.css` são gerados;
  `theme.css` guarda só os derivados com consumidor (`--tl-size-focus-offset`
  e `--tl-size-hairline`), `base.css` traz o reset e `utilities.css` traz
  `.tl-visualmente-oculto`.
- `.agents/skills/talune-css`: skill local com as regras de CSS do cliente —
  camadas, nomenclatura de token e de classe em português, `<style>` scoped do
  Svelte 5, `@scope` só para conteúdo projetado, isenção dos arquivos gerados e
  método de hash da própria entrada no `skills-lock.json`.
- `engine/src/mac.rs`: `MacEngine::start` tolerante sem sessão (tokens vazios,
  `eprintln` e segue deslogado, como o `run()` do Windows) e dispatcher com
  `with_login(LoginManager)`; sem pipe, sem daemon, sem spawn.
- `src-tauri/src/engine.rs` + `src-tauri/Cargo.toml`: `request()` no macOS via
  `MacEngine::dispatch` in-process (tradução `ProtocolError` para
  `EngineError`); Windows segue no pipe e outra plataforma responde
  `engine_unavailable`. Dependência `taluned-win = { path = "../engine" }` só
  em `cfg(target_os = "macos")`.
- `src-tauri/src/commands/mod.rs`: `auth_autorizar_embutido` com fake-first
  (`TALUNE_FAKE=1` curto-circuita antes do engine) e `MacEngine::start()`
  pulado no fake, sem tocar Keychain nem rede.
- `src/App.svelte` e `src/routes/*.svelte`: classes do shell em português
  (`casca`, `cabecalho`, `marca`, `navegacao`, `rodape`, `rota`, `nota-rota`,
  `lista-boas-vindas`) com `<style>` scoped mínimo, só sobre token, sem UI
  nova. `App.svelte` tem atalho de teclado "Pular para o conteúdo" usando
  `.tl-visualmente-oculto`.

## [0.1.0] - 2026-11-04

### Added

- Repositório criado com branch `develop` e versão `0.1.0`.
- Frontend Vite 8 com Svelte 5 (runes) e TypeScript, sem SvelteKit e sem SSR.
- `svelte-spa-router` 5.1.1 com roteamento por hash e tabela de rotas tipada.
- Sete rotas vazias: auth, home, busca, biblioteca, detalhe, fila/playback e
  settings.
- Focus manager por `data-focus-key`, preparado para D-pad.
- `src-tauri` com Tauri 2, CSP declarada e capability por comando.
- Comando `client_info`, único comando exposto, sem campo de segredo.
- Consumo dos tokens do `talune-design` com lock SHA-256 e teste de
  sincronização.
- Testes de contrato de rota, de sincronização de token e de tripwire de
  segredo.

### Security

- Nenhum segredo cruza para o WebView: a capability da janela concede apenas
  `allow-client-info` e a CSP não abre `connect-src` para a rede.
