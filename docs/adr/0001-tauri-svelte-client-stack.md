# ADR 0001 — Cliente Svelte 5 com Tauri 2

Status: aceito em 2026-11-03.

Revoga o ADR 0004 e o ADR 0006 de `talune-windows` e a parte de UI do ADR 0003
do mesmo repositório. Mantém o ADR 0001 (engine em sidecar) e o ADR 0005
(segurança de processo) de `talune-windows`.

## Contexto

O produto precisa entregar a mesma experiência em cinco alvos: Windows 11,
macOS 13+, Android, iOS 16.4+ e Android TV. A estratégia anterior mantinha uma
UI nativa por plataforma: Rust com `windows-reactor` no Windows, SwiftUI no
Apple e Compose no Android. Isso exigia quatro implementações de tela, quatro
estados de UI e quatro ciclos de correção para o mesmo defeito visual.

O design system já é multiplataforma. `talune-design` é a fonte única de tokens,
tipografia, cor e movimento. O que faltava era uma camada de UI capaz de
consumir esses tokens em todos os alvos sem reescrever o produto.

O `windows-reactor` ficou em preview (`0.100.0`), exige pin, está vendorizado
com 79.012 linhas, das quais 55.446 são binding gerado, e não cobre mobile nem
TV. O app Windows tem 20.934 linhas; 7.528 (36,0%) constroem a árvore de
widgets e 7.264 (34,7%) são estado e lógica manual. A camada de apresentação não
é reutilizável fora do WinUI 3.

Tauri 2 não é Electron. Ele não embute Chromium nem Node: usa o mesmo WebView
do sistema que qualquer shell moderno usa — WebView2 no Windows, WKWebView no
Apple e System WebView no Android. O peso extra é de poucos MB. O que ele
adiciona é shell Rust, bundler, capabilities, CSP, updater e projeto mobile.

O contrato está em `talune-protocol` 0.10.0/wire 1.12. O cliente tem piso 1.11 e
deve degradar por método quando `settings.*` responder `unsupported_method`.

## Decisão

1. A stack do cliente é Svelte 5 com runes, Vite como SPA e Tauri 2 como shell.
2. Não há SvelteKit, SSR, Next, Astro nem runtime de navegador embutido. O
   WebView é sempre o do sistema operacional.
3. O cliente vive em `talune-client`: `src/` para Svelte e `src-tauri/` para o
   shell Rust.
4. O cliente do named pipe fica em
   `talune-core/crates/talune-engine-pipe`, por decisão do ADR 0002. O
   `src-tauri` só traduz comando em chamada tipada e reemite eventos.
5. Comandos Tauri são agrupados por intenção do usuário, nunca por campo. Uma
   chamada por ação; posição de reprodução vai por `Channel` a 1–4 Hz.
6. Token, JWT, `device_code`, URL assinada, `client_secret` e callback com
   código nunca cruzam para o WebView, para disco ou para log. DPAPI, Keychain
   e Keystore ficam na camada de plataforma.
7. O CSS é puro, gerado dos tokens de `talune-design`. Sem Tailwind. A
   atmosfera default é `--tl-atmosphere: none`; Mica e glass são opt-in.
8. Os cinco alvos entram no 0.1. A ordem de ataque é Windows, macOS, Android,
   iOS e Android TV.
9. O toolchain Windows migra de GNU para MSVC antes do primeiro código de UI.
10. `talune-windows`, `talune-apple` e `talune-android` são arquivados depois da
    extração. Os repositórios ativos estão definidos no ADR 0002:
    `talune-protocol`, `talune-core`, `talune-audio`, `talune-design` e
    `talune-client`.

## Consequências

Positivas:

- Uma implementação de tela serve os cinco alvos.
- O design system vira CSS consumido direto, sem gerador nativo por plataforma.
- O shell Rust mantém capabilities, CSP, updater e ciclo de vida sob controle.
- O WebView do sistema evita Chromium embutido e mantém o binário pequeno.
- `talune-core`, `talune-audio` e o contrato não mudam quando a UI muda.
- Ferramental web de acessibilidade e teste fica disponível no cliente.

Negativas:

- O WebView é fragmentado: WebView2 evergreen no Windows, WKWebView no Apple e
  System WebView no Android. O baseline de CSS precisa ser declarado.
- Não há controle nativo de widget; foco, D-pad e leitor de tela dependem do
  WebView e de ARIA correto.
- iOS e Android exigem plugin nativo para áudio em background, Media3 e Now
  Playing.
- A fronteira de segredo passa a ser o WebView; CSP e capabilities viram
  invariante de teste.
- Tipos Rust e TypeScript podem divergir; a geração e o teste de drift entram no
  CI.
- A migração de GNU para MSVC bloqueia o build Windows até o spike S1 passar.

## Alternativas rejeitadas

- Dioxus 0.7: UI em Rust, mas ecossistema menor, mobile e TV menos provados e
  todo o design system reescrito em `rsx!`.
- Slint: licença GPLv3 incompatível com a regra do repositório, DSL nova e perda
  dos componentes do design.
- Tauri com React: bundle maior e nenhum ganho sobre Svelte para este app.
- Tauri com Astro: framework de conteúdo, não de app interativo.
- SvelteKit: SSR é peso morto dentro de um shell desktop e mobile.
- Continuar com `windows-reactor`: preview, vendor de 79.012 linhas, sem
  caminho para mobile, iOS ou TV.

## Gatilho de reversão

A camada Rust permanece intacta em qualquer cenário: contrato, core, plataforma
e engine não dependem da UI.

- Se o spike S4 (IPC sob carga) ou o S6 (lista de 5 mil itens) falhar, a UI é
  reescrita; a arquitetura não muda.
- Se o S2 (WebView2 ausente ou antigo) falhar, a saída é bootstrapper obrigatório
  ou corte de sistema operacional, não troca de stack.
- Se S4 e S6 falharem juntos e não houver correção em uma iteração, a stack é
  reavaliada por ADR novo. O custo fica limitado a `talune-client`.

## ADRs anteriores

| ADR | Repositório | Efeito |
| --- | --- | --- |
| 0004 — UI Rust com `windows-reactor` (`docs/adr/0004-ui-rust-windows-reactor.md`) | `talune-windows` | revogado por inteiro |
| 0006 — Shell com `windows-reactor` 0.100.0 (`docs/adr/0006-reactor-shell.md`) | `talune-windows` | revogado por inteiro |
| 0003 — `windows-rs` como binding canônico (`docs/adr/0003-windows-rs-canonical.md`) | `talune-windows` | parcial: segue canônico para Win32, COM e WinRT no engine e na plataforma; deixa de valer para a UI |
| 0003 — UI desacoplada por IPC (`docs/adr/0003-ui-ipc.md`) | `talune-core` | já superado pelo ADR 0005; a premissa de UI nativa não vale mais |
| 0001 — Um repo para macOS e iOS (`docs/adr/0001-one-apple-repo.md`) | `talune-apple` | emenda necessária: a alternativa "UI cross-platform" deixa de ser rejeitada |
| 0001 — Um repo para Android e Android TV (`docs/adr/0001-one-repo-two-form-factors.md`) | `talune-android` | emenda necessária: a alternativa "UI web" deixa de ser rejeitada |

Os ADRs de produto não são editados por este repositório. Cada dono registra a
revogação ou a emenda no próprio repo.

## Pendências

- `talune-windows`: revogar 0004 e 0006 e ajustar 0003.
- `talune-apple` e `talune-android`: emendar o ADR 0001 de cada repo.
- `talune-design`: ADR da atmosfera opt-in e do contrato CSS web.
- `talune-protocol`: doc de fronteira do cliente.
- `talune-core`: alinhar a 0.10.0/wire 1.12 e expor a API do cliente.
