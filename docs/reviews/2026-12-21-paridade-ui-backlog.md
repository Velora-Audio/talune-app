# Backlog — RUN 2026-12-21-paridade-ui (pós-lots, versionado)

> Decisão do autor: ao concluir lots (P01–P19) + backlog (P20–P21), fazer a organização geral do repo
> (legado, TidalGPUI, pastas do disco) em documento /plan separado — nada de limpeza antes disso.

## P20 — tema nativo por plataforma (KDE, GNOME, Windows, Mac)
- Pedido (verbatim): "Nativo no KDE, GNOME, Windows e Mac. (como o tauri tinha as transparencias no Talune Mica do Windows 11 e Transparencias e accent color do mac)"
- Crate: `native-theme` ([crates.io](https://crates.io/crates/native-theme), [fonte](https://github.com/tiborgats/native-theme)) — checar API/versão e licenciamento antes de integrar.
- Escopo: ler tema/accent da plataforma (KDE/GNOME dark-mode + accent, Mica/vibrancy no Windows 11, vibrancy + accent no macOS) e aplicar em `crates/app/src/theme` (tokens) + superfícies (player bar, pill, popovers); transparências reais onde o compositor permitir.
- Por que backlog e não lot agora: mexe em `platform`/`theme` + janelas nativas por SO; exige verificação visual nos 4 alvos e risco de regressão no Breeze titlebar recém-estabilizado. Entra após P01–P19 verdes.

## P21 — tray icon nativo (avaliar se faz sentido)
- Crate: [gpui-tray](https://github.com/domenkozar/gpui-tray) — avaliar API, manutenção, licenciamento e compatibilidade antes de integrar.
- Escopo da avaliação: StatusNotifier (KDE) vs AppIndicator (GNOME) vs Win/mac nativo; convivência com o menu global D-Bus e o `globalmenu.rs` já existentes; esconder-para-tray vs fechar; autostart; single-instance.
- Critérios de aceite futuros: ícone com menu (play/pause, próxima, mostrar/sair) nos 4 alvos sem regressão no titlebar Breeze; sem quebrar `cargo test --workspace`.

## P22 — DB local para o que é lido com frequência (QOL, sem mexer em layout)
- Pedido (verbatim): "usar o nosso db local para armazernar coisas que sao usadas/lidas com frequencia. Capas de musica, ultima reproducao do player, settings, cache também... Melhorias de QOL sem afetar layouts"
- Ponto de partida: já existe SQLite local (`rusqlite`, estatísticas de `favorites`, `listen_started_ms`/`record_listen_detached`, última faixa restaurada do banco no boot). Levantar o que ainda é arquivo/rede e cabe no banco: capas (BLOB + `album_video_covers`-like cache com TTL), última reprodução (posição inclusa, não só faixa), settings (migrar do JSON 0600? avaliar), cache genérico KV (respostas TIDAL idempotentes).
- Escopo: só leitura/escrita e migração; zero mudança visual. Migrações via `rusqlite_migration` (`user_version`) já usadas no repo.
- Critérios de aceite futuros: boot offline mostra capa/última faixa/settings do banco; sem regressão de `cargo test --workspace`; sem nenhuma alteração de layout.
- Critérios de aceite futuros: segue o sistema (claro/escuro + accent) sem setting manual; Mica no Win11 e vibrancy no mac como no Talune-Tauri; sem quebrar `cargo test --workspace` + verificação visual por plataforma.

## Dívida polimento aceita — P07 (não bloqueia; veredito do orquestrador: CLEAN)
- Dois Minors do review r1, ambos pré-classificados non-blocking e deixados de fora de propósito pelo implementador:
  (1) `actual` pode ficar stale se `Started` chegar com id divergente (lifecycle limpa em `QueueChanged`-new/`Stopped`);
  (2) literais `px()` no popover de qualidade (segue o padrão dos popovers existentes).
- Critério aplicado: zero Critical/Important + spec ✅ + suite verde = CLEAN. Reabrir fix-round por polish seria thrash.
- Se voltarem a incomodar, viram task própria; por ora ficam aqui registrados.
