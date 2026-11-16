# Bandeja e fechar continua tocando desde o boot

Data: 2026-11-15.

## Contexto

A preferência `janela.fechar` existia só na UI: o shell guardava a flag em
memória, nascia desligada e só a recebia quando a tela de Configurações abria.
Quem ligava a opção e reiniciava o app perdia o comportamento até reabrir a
tela. Também não havia bandeja: com a janela escondida, o único caminho de volta
era um segundo processo (instância única) e o único caminho de saída era o
Gerenciador de Tarefas.

## Decisão

- **Shell é dono da preferência.** `src-tauri/src/janela.rs` grava
  `janela.json` em `app_config_dir` (mesmo padrão de `updater.json`), lido no
  `setup` antes da janela abrir (`commands::restaurar_fechar_oculta`). Arquivo
  ausente ou corrompido vale `false`.
- **Dois comandos, uma verdade.** `janela_fechar_oculta_set` grava o estado
  gerenciado e o arquivo; `janela_fechar_oculta_get` devolve
  `JanelaFecharOculta { oculta }`. A UI lê o shell no boot e não é mais fonte.
- **`localStorage` aposentado.** O store `fecharContinuaTocando` chama
  `janela_fechar_oculta_get` ao iniciar; o valor antigo (`ligado`) é migrado
  uma vez quando o shell está desligado e a chave é apagada em seguida.
  `sincronizar()` passou a reler o shell, mantendo a chamada que as
  Configurações já fazem ao montar.
- **Bandeja com Tauri 2.** `src-tauri/src/tray.rs` monta
  `TrayIconBuilder` com o ícone do app, tooltip `Talune` e menu
  `Mostrar Talune`, `Tocar/Pausar`, `Próxima`, `Anterior`, `Sair`. Clique
  esquerdo mostra e foca a janela principal (`reexibir_janela`); o menu abre no
  botão direito (`show_menu_on_left_click(false)`). `Sair` chama `app.exit(0)`
  e passa por `RunEvent::Exit` → `engine::shutdown_engine`.
- **Sem regra nova de fila.** Os itens de reprodução chamam os comandos
  existentes (`queue_status` + `queue_pause`/`queue_play(None)`,
  `queue_next`, `queue_previous`) pelo mesmo caminho da UI; falha do engine é
  ignorada no menu e não derruba o app.
- **Rótulos seguem o idioma do sistema** (pt-BR, en, es): `GetUserDefaultUILanguage`
  no Windows; `LC_ALL`/`LC_MESSAGES`/`LANG` nos demais. Idioma fora dos três cai
  em pt-BR.
- **Feature de crate já usado:** `tray-icon` no `tauri` e `Win32_Globalization`
  no `windows`. Sem dependência nova.
- **Texto da linha `janela.fechar`** nos três dicionários: fechar manda para a
  bandeja, o ícone volta e `Sair` encerra; macOS segue escondendo sem sair.

## Fronteiras

- macOS: a bandeja funciona e `CloseRequested` continua escondendo a janela.
- Linux: compila; bandeja depende do AppIndicator do ambiente.
- A UI não decide nada: alternar manda a intenção, ler mostra o que o shell
  devolve.

## Testes

- Rust: `janela` (arquivo ausente, corrompido, ida e volta, criação de pasta) e
  `tray` (id de item → ação, item desconhecido, rótulos por idioma, tag de
  idioma, `langid` do Windows).
- TS: store carrega do shell no boot, migra o valor antigo uma vez, reverte na
  recusa e relê em `sincronizar()`.

## Gaps

- O rótulo de `Tocar/Pausar` é fixo; o menu não reflete o estado de reprodução
  (exigiria evento de status para a bandeja).
- O idioma da bandeja no macOS só vem do ambiente quando o app é aberto pelo
  terminal; aberto pelo Finder, cai em pt-BR.
- O menu não tem separador antes de `Sair` (sem `PredefinedMenuItem` nesta
  fatia).
