# ADR 0002 — Topologia de repositórios: núcleo portátil, áudio nativo e cliente

Status: aceito em 2026-11-04.

Complementa o ADR 0001 (cliente Svelte 5 + Tauri 2), que continua valendo. Os
itens 4 e 10 do ADR 0001, que colocam o cliente do named pipe em
`talune-platform`, ficam substituídos por este ADR. O nome `talune-platform` é
abandonado.

## Contexto

O plano do programa 0.1 previa um repositório `talune-platform` com o cliente do
engine, o supervisor, o sidecar WASAPI, o DPAPI e o CoreAudio. A medição da
fronteira mostrou que esse repositório receberia 9.036 linhas: 4.287 do engine
Windows, 3.877 do cliente do engine, 794 do Apple e 78 do ipc.

Dessas 9.036 linhas, apenas 1.801 tocam API de sistema operacional — 19,9%. As
outras 7.235 linhas, ou 80,1%, são portáteis. O cliente do named pipe é 95,3%
portátil. O CLI do core já fala o pipe em
`talune-core/crates/talune-cli/src/main.rs:944`.

Se o transporte ficasse em `talune-platform`, o core não poderia consumi-lo sem
inversão de dependência: `talune-core` passaria a depender de `talune-platform`,
ou o CLI manteria uma terceira cópia do mesmo código.

O ADR 0001 já tinha decidido Svelte 5 com Tauri 2 e mantido o engine Windows em
processo separado. Faltava decidir onde cada parte do engine mora.

## Decisão

1. `talune-protocol` não muda.
2. O transporte do engine vai para `talune-core`, no crate
   `crates/talune-engine-pipe`: cliente do named pipe, framing, handshake,
   timeout, reconexão, supervisão do processo do sidecar e serialização do wire.
   O crate é gated por `cfg(target_os)` onde precisar e não depende de
   `talune-api` nem de `talune-player`.
3. O repositório novo `talune-audio` recebe só o que toca API de sistema
   operacional: o sidecar WASAPI do Windows, o DPAPI e o armazenamento de
   segredo, e o CoreAudio do Apple.
4. O `talune-client` fica com o shell Tauri, a UI Svelte e o áudio nativo de
   mobile: Media3 no Android e `AVAudioSession` no iOS.
5. A normalização de dados vindos do engine, incluindo `trackResult` e
   `lyricsResult`, fica no `talune-core`, porque é transformação portátil e roda
   nos cinco alvos.
6. O resultado é 5 repositórios ativos (`talune-protocol`, `talune-core`,
   `talune-audio`, `talune-design`, `talune-client`), 3 workspaces Cargo e 3
   repositórios arquivados (`talune-windows`, `talune-apple`, `talune-android`).
7. O repositório `talune-platform` não existe. O nome é abandonado.

## As quatro topologias consideradas

| Topologia | Descrição | Resultado |
| --- | --- | --- |
| A — `talune-platform` | Repo separado com transporte, supervisor, sidecar, DPAPI e CoreAudio. | 5 repos; a tag do áudio cobre também o transporte e 80,1% do repo é portátil. |
| B — workspace no core | Sidecar, CoreAudio e transporte entram em `talune-core`. | 4 repos; a release do áudio fica acoplada à do core e o workspace fica misto. |
| C — dentro do client | Áudio e transporte entram em `talune-client/src-tauri`. | 4 repos; o áudio morre com a UI e um segundo cliente não o reutiliza. |
| D — híbrido | Transporte no core, áudio nativo em repo próprio, mobile no cliente. | 5 repos; cada tag corresponde ao seu ativo. Escolhida. |

## Justificativa

- 1.801 linhas tocam API de SO. O quinto repositório se justifica por elas, não
  pelas 7.235 linhas portáteis que o plano antigo colocaria nele.
- O transporte é 95,3% portátil e o CLI do core já precisa dele. Mantê-lo no
  core evita dependência invertida e a terceira cópia do framing.
- O áudio é o ativo que precisa sobreviver a uma reescrita de UI. Fora do
  `talune-client`, ele não é reescrito quando a UI muda.
- A normalização de `trackResult` e `lyricsResult` é portátil. No core, roda nos
  cinco alvos e não duplica por cliente.
- Cada repositório versiona sozinho. Um fix de transporte bumpa o core; um fix
  de áudio bumpa o `talune-audio`; um fix de UI bumpa o cliente.

## Consequências

Positivas:

- Cada tag corresponde a um ativo: contrato, núcleo, áudio e cliente.
- O áudio nativo fica protegido de reescritas de UI.
- O CLI, o `talune-ffi` e o shell passam a usar o mesmo transporte.
- O cliente fica só com shell, UI e plugin de mobile.
- A fronteira de segredo continua fora do WebView.

Negativas:

- O core ganha código gated de sistema operacional. É o risco estrutural da
  decisão, registrado abaixo.
- O `talune-audio` tem duas árvores Cargo, `windows/` e `apple/`, com uma tag
  só. Um fix de CoreAudio bumpa a tag que o sidecar Windows também usa.
- O cliente acumula glue de plataforma nos plugins Media3 e `AVAudioSession`.
- São 5 repositórios para um desenvolvedor só: CI, changelog, tag e proteção de
  branch em cada um.
- Bumps cruzados: core para áudio, áudio para cliente no macOS e core para
  cliente. Cada bump é um PR e um checkout de CI.

## Risco aceito e mitigação

O risco aceito é que `talune-engine-pipe`, dentro do `talune-core`, vire porta
de entrada para código específico de sistema operacional. Se ele encostar em
`talune-api` ou `talune-player`, o núcleo deixa de compilar nos cinco alvos.

Mitigação estrutural:

1. O crate fica isolado, com dependências próprias e gated por `cfg(target_os)`.
2. `talune-engine-pipe` não depende de `talune-api` nem de `talune-player`.
3. O CI do core roda matriz por alvo, incluindo Android e iOS. Um import
   proibido quebra o build no alvo errado.
4. `talune-api`, `talune-library` e `talune-player` não dependem de
   `talune-engine-pipe`.

A dívida antiga continua: hoje o CI do core só cobre ubuntu e windows. A matriz
de cinco alvos é pré-requisito para a mitigação valer.

## Alternativas rejeitadas

- A — `talune-platform` separado: mantém 80,1% de código portátil num repo de
  áudio e força inversão de dependência ou terceira cópia do transporte.
- B — workspace único no core: economiza um repo, mas acopla release de áudio à
  do core e transforma `cargo test --workspace` num alvo dependente.
- C — áudio dentro do client: viola a independência da UI e impede reuso por um
  segundo cliente.

## Gatilho de reversão

- Se o `talune-audio` custar mais que o risco de acoplar a release do áudio à do
  core, o áudio pode voltar para o core por ADR novo, com tag por crate e
  `default-members` no workspace.
- Se o Windows abandonar o processo separado e revogar o ADR 0016, o transporte
  pode voltar para o cliente. Exige ADR novo e revisão de segurança, porque o
  DPAPI passaria para o processo da UI.

## ADRs anteriores

| ADR | Efeito |
| --- | --- |
| 0001 — Cliente Svelte 5 com Tauri 2 (`docs/adr/0001-tauri-svelte-client-stack.md`) | continua válido; itens 4 e 10 são substituídos por este ADR |

## Pendências

- Criar `talune-audio` com `windows/sidecar`, `windows/secret` e
  `apple/apple-audio`.
- Criar `crates/talune-engine-pipe` no `talune-core`.
- Extrair o transporte e o supervisor em modo move-only.
- Ampliar o CI do core para macOS, Android e iOS.
- Atualizar `AGENTS.md`, `GOALS.md`, `project-map.json` e `README.md`.
