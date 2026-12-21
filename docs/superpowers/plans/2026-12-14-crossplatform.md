# Plano — coerência Windows/macOS/Linux da moldura própria

## Global Constraints
- Crate: `talune-app` (crates/app). Comentários e identificadores em português, como o código existente.
- Não introduzir dependências novas além das citadas. Nada de `git stash`.
- Validar com `cargo check -p talune-app` e `cargo test --workspace --no-fail-fast`; sem warnings novos.
- Faça só o seu brief. Commits: `fix: <descrição em português>`.

### Task 1: dbus e menu global só no Linux
Files: crates/app/Cargo.toml, crates/app/src/globalmenu.rs, crates/app/src/shell/mod.rs
- Mover `dbus = "0.9"` para `[target.'cfg(target_os = "linux")'.dependencies]`.
- Em `globalmenu.rs`: `EstadoMenuGlobal`, `AcaoMenuGlobal`, `ItemMenu`, `item`, `montar` e o leitor de estado continuam para todos os sistemas (o popup do hambúrguer usa `montar` em todos). Tudo que usa `dbus` (`use dbus::...`, `iniciar`, `rodar`, `responder`, helpers de serialização, `INTROSPECT`, constantes BUS_NAME/OBJECT_PATH/REVISION) fica sob `#[cfg(target_os = "linux")]`.
- `aplicar_acao_menu_global` deve continuar acessível em todos os sistemas: faça o popup do hambúrguer (`app_menu_popup`) disparar as mesmas ações via `aplicar_acao_menu_global` ao clicar num item (se já não faz) e fechar o popup; assim não há código morto fora do Linux.
- Teste: um `#[cfg(test)]` em globalmenu.rs verificando que `montar` habilita "Entrar" só deslogado e "Sair" só logado.

### Task 2: barra de título — Windows, comentários e kwinrc
Files: crates/app/src/shell/mod.rs, crates/app/src/theme/tokens.rs
- Windows: o GPUI faz hit-test por `window_control_area`. Adicionar `.window_control_area(gpui_kit::WindowControlArea::Drag)` em `titlebar-drag`, `::Close`/`::Min`/`::Max` nos botões de `grupo_botoes` (verifique os nomes exatos no gpui/gpui_kit reexportado; se não houver reexport, reexporte em gpui_kit). Manter `start_window_move`/`zoom_window`/`show_window_menu` apenas fora do Windows (`#[cfg(not(target_os = "windows"))]` ou `cfg!`) para não brigar com o hit-test nativo.
- `layout_botoes`: ler kwinrc só em `target_os = "linux"`; nos demais, padrão à direita (Min, Max, Fechar).
- Remover os três blocos `///` duplicados acima de `fn titlebar` deixando um só, fiel ao código atual. Corrigir o comentário em main.rs que diz "Linux: decoração nativa do sistema" (agora é Client em todos).
- `RAIL_FUNDO` ficou sem uso em tokens.rs: remover se não houver outra referência.
- Teste: nenhum novo necessário; suite verde e `cargo check` sem warnings novos.

### Task 3: restaurar e salvar a geometria da janela fora do render
Files: crates/app/src/main.rs, crates/app/src/shell/mod.rs
- main.rs: se `app_settings.window_state` existir e w/h >= 400x300, abrir com esse tamanho (`Bounds` com origem salva quando o display contém o ponto; senão `Bounds::centered` com o tamanho salvo) e `WindowBounds::Maximized(b)` quando `maximizada`; senão o comportamento atual (1280x800 centralizado).
- shell/mod.rs: remover o bloco de persistência de geometria de dentro de `render`. Em `Shell::new`, registrar `cx.observe_window_bounds(window, ...)` que só agenda o save com debounce (~500 ms, via `cx.spawn` + timer do executor, cancelando o anterior ao guardar a `Task` num campo) e grava `settings.window_state` + `settings.save(dirs)`. Remover o campo `janela_ultimo_save` se ficar sem uso.
- Extrair a escolha dos bounds iniciais numa função pura testável (ex.: `fn bounds_iniciais(salvo: Option<&JanelaEstado>) -> Option<(f32,f32,f32,f32,bool)>` ou similar) com teste unitário cobrindo: None, estado pequeno demais (ignorado) e estado maximizado.
