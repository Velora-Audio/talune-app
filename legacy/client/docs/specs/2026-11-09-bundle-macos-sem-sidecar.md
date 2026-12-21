# Spec: bundle macOS sem sidecar `taluned-win`

## Capability Map aprovada

| module id | Responsabilidade | Depende de |
|---|---|---|
| bundle-macos-sem-sidecar | retirar `taluned-win` do bundle/dev no mac sem quebrar Windows | shell Tauri, script sidecar, dev-talune.sh |

Build order: sozinho. Fora do escopo: cofre macOS, fila, auth, decode, tokens, UI.

## Objective

Hoje o bundle mac declara `taluned-win` que nunca executa no mac, e o dev no mac compila esse binário só para satisfazer o `tauri-build`. Sucesso: `npx tauri dev` e `npx tauri build --debug` no mac funcionam sem `src-tauri/binaries/`; Windows continua gerando e empacotando o sidecar; nenhum passo de sidecar roda no mac.

## Contexto verificado no código

- `src-tauri/tauri.conf.json:6-12`: `build.beforeBundleCommand` = `npm run build:sidecar`; base vale para todas as plataformas.
- `src-tauri/tauri.conf.json:52-57`: `bundle.externalBin: ["binaries/taluned-win"]` na config base; portanto exigido também no mac.
- `scripts/build-sidecar.mjs:10-29`: `targetTriple()` usa `TAURI_ENV_TARGET_TRIPLE` ou `rustc -vV host:`; fallback `x86_64-pc-windows-gnu`.
- `scripts/build-sidecar.mjs:31-49`: compila `engine/Cargo.toml --release` e copia `target/release/taluned-win{ext}` para `src-tauri/binaries/taluned-win-<triple>{ext}`; falha se binário ausente (`:42-44`).
- `engine/src/main.rs:1-2`: `compile_error!` fora de Windows/macOS: binário só faz sentido no Windows.
- `engine/src/main.rs:10-12`: no macOS `main` só retorna erro (`bail!("taluned-win is Windows-only; macOS uses MacEngine in-process")`); nunca toca áudio.
- `engine/src/mac.rs:22-24`: `pub struct MacEngine { player, dispatcher }`; motor mac é in-process via CoreAudio, sem daemon/sidecar.
- `dev-talune.sh:42-61`: passo `[1/3]` procura `src-tauri/binaries/taluned-win-*` e roda `node scripts/build-sidecar.mjs` quando ausente ou desatualizado; comentário `:42` diz "exigido pelo tauri-build".
- `dev-talune.sh:63-64`: passo `[2/3]` já documenta "Motor macOS é in-process (MacEngine via CoreAudio). Não requer daemon" — contradiz o passo `[1/3]`.
- `package.json:19`: `"tauri": "cross-env CARGO_TARGET_DIR=C:/tleng/tauri-dev tauri"`; caminho Windows (`C:/tleng/tauri-dev`) no script genérico. `package.json:20`: `dev:trace` usa esse `tauri dev`. No mac o dono usa `dev-talune.sh` com `npx tauri dev` (`dev-talune.sh:89-91`), sem `CARGO_TARGET_DIR`.

## Base oficial Tauri 2 (pesquisa)

- Config por plataforma: além de `tauri.conf.json`, Tauri lê `tauri.linux.conf.json`, `tauri.windows.conf.json`, `tauri.macos.conf.json`, `tauri.android.conf.json`, `tauri.ios.conf.json` e faz merge com a config principal. Fonte: `https://v2.tauri.app/reference/config/#platform-specific-configuration` e `https://v2.tauri.app/develop/configuration-files/#platform-specific-configuration`.
- Merge segue JSON Merge Patch (RFC 7396): objetos fundem chave a chave; **arrays substituem por inteiro**, inclusive aninhados. Exemplo da doc: `bundle.resources` da plataforma substitui a base, não estende. Mesma regra vale para `bundle.externalBin` e `app.windows` (omitido na plataforma = default, não valor da base).
- `beforeBundleCommand` recebe `TAURI_ENV_PLATFORM`, `TAURI_ENV_ARCH`, `TAURI_ENV_FAMILY`, `TAURI_ENV_TARGET_TRIPLE` (e `TAURI_ENV_DEBUG` em debug). Fonte: `https://v2.tauri.app/reference/config/#beforebundlecommand`. Permite hook condicional, mas hook por plataforma via config continua mais limpo.
- `externalBin` usa padrão `binary-name{-target-triple}{.system-extension}`; doc manda prover binário para toda plataforma alvo. Fonte: `https://v2.tauri.app/reference/config/#externalbin`. Remover da resolução mac elimina a exigência.
- Verificação sem Windows: `tauri inspect` / merge de config mostra resolução final; `tauri build --debug` no mac valida ausência do sidecar.

## Opções

### A. Mover `externalBin` + `beforeBundleCommand` para `tauri.windows.conf.json` (recomendada)

Remover `bundle.externalBin` e `build.beforeBundleCommand` da base; criar `src-tauri/tauri.windows.conf.json` com ambos. Base mac resolve sem sidecar; Windows resolve com sidecar.

Prós: mecanismo oficial; dev e bundle mac param de exigir `binaries/`; Windows inalterado; `beforeBundleCommand` deixa de rodar no mac.
Contras: dois arquivos de config para manter; quem lê só a base não vê o sidecar (mitigar com comentário/apontador na base — sem violar "sem comentário novo em código": comentário em JSON de config é doc de build, aceitar só se dono aprovar; senão documentar na spec/route).
Detalhe de merge: como arrays substituem, basta o windows conf declarar `externalBin: ["binaries/taluned-win"]`. Não criar `tauri.macos.conf.json` com array vazio salvo se for preciso neutralizar outra camada (ex. `--config` CLI); base sem a chave já resolve `null`/ausente no mac.

### B. `build-sidecar.mjs` no-op fora do Windows

Guardar no início do script: se `TAURI_ENV_TARGET_TRIPLE`/`process.platform` não for Windows, imprimir aviso e sair 0 sem compilar/copiar.

Prós: uma linha de defesa barata; protege dev mac mesmo sem mexer em config.
Contras: sozinho NÃO resolve — `tauri-build` continua exigindo o arquivo `binaries/taluned-win-<triple>` declarado em `externalBin` e falha sem ele; manteria sidecar fantasma no mac. Só faz sentido como complemento da A (evitar build acidental do engine Windows-only no mac).

### C. Manter base + `tauri.macos.conf.json` zerando

Manter base como está e criar `tauri.macos.conf.json` com `externalBin: []` e `beforeBundleCommand: null`.

Prós: Windows intocado no arquivo atual.
Contras: base continua mentindo (declara Windows-only como global); todo dev mac depende de override para corrigir; `beforeBundleCommand: null` precisa confirmar aceitação de `null` no schema; pior legibilidade que A. Rejeitar salvo veto do dono a mexer na base.

## Recomendação

A, com B como guarda complementar: mover sidecar para `tauri.windows.conf.json`; adicionar early-return no `build-sidecar.mjs` fora do Windows como trava de segurança.

## Efeito no `dev-talune.sh`

- Passo `[1/3]` (`dev-talune.sh:42-61`) some no mac: apagar busca de `taluned-win-*`, comparação `find ... -newer` e chamada `node scripts/build-sidecar.mjs`.
- Renumerar passos (`[0/2]`, `[1/2]`, `[2/2]`) ou manter numeração com passo removido marcado — decidir com dono; renumerar é mais limpo.
- Manter `[2/3]` (vira `[1/2]`): mensagem in-process continua verdadeira e passa a ser a única verdade.
- Opcional: avisar e apagar `src-tauri/binaries/taluned-win-*` obsoleto se existir (só listados, nunca `rm` silencioso sem confirmação — passo irreversível pede confirmação em prosa).
- `.gitignore` deve seguir ignorando `src-tauri/binaries/` (artefato); só documentar, não afrouxar (AGENTS.md §9: parar antes de alterar `.gitignore` para permitir artefato).

## Efeito no `CARGO_TARGET_DIR`

- `package.json:19` com `C:/tleng/tauri-dev` é Windows-only e quebra/sem sentido no mac se alguém rodar `npm run tauri dev` no mac.
- Opções: (1) mover `CARGO_TARGET_DIR` para script/`.cmd` do Windows e deixar `"tauri": "tauri"` genérico; (2) condicionar por SO via `scripts/tauri-dev.mjs` que seta a var só em `win32`; (3) documentar que no mac o entrypoint é `dev-talune.sh` e `npm run tauri` é Windows.
- Recomendada: (1) — var de path Windows não pertence a script cross-platform; `dev-talune.sh` já prova que mac não precisa dela. Confirmar com dono nome do script Windows antes de implementar.

## Testes

- Mac sem `binaries/`: `rm -rf src-tauri/binaries` (após backup/confirmação) + `npx tauri build --debug`; esperado: build passa, `.app`/`.dmg` sem `taluned-win`.
- Mac dev: `./dev-talune.sh` do zero sem `binaries/`; esperado: sobe sem compilar sidecar, log sem `[1/3] Compilando sidecar`.
- Windows segue gerando sidecar — sem Windows físico: `npx tauri inspect` (ou `tauri build --debug --dry-run` se disponível na CLI 2.12) com target Windows mostrando `externalBin` resolvido + `beforeBundleCommand`; CI Windows roda `npm run build:sidecar` e confere `src-tauri/binaries/taluned-win-<triple>.exe` + bundle contendo o binário.
- Gate do repo inalterado: `npm ci`, `npm run check`, `npm run test`, `cargo fmt/clippy/test` em `src-tauri`.

## Critérios de aceite

1. `tauri.conf.json` base sem `externalBin` e sem `beforeBundleCommand` de sidecar.
2. `tauri.windows.conf.json` declara ambos; merge no Windows idêntico ao comportamento atual.
3. Mac: `npx tauri dev` e `npx tauri build --debug` passam com `src-tauri/binaries/` ausente.
4. `dev-talune.sh` sem passo de sidecar; mensagem in-process permanece.
5. `npm run tauri` sem path `C:/...` no caminho genérico (movido/condicionado).
6. Windows: sidecar continua compilado e empacotado (verificado via inspect/CI).
7. `docs/route.md`/`docs/status.md` atualizados; sem menção a tema privado; sem segredo em doc.

## Boundaries

- Always: não quebrar Windows; verificar merge de config antes de remover; manter CSP/capabilities intactas (AGENTS.md §5.4: CSP só no `tauri.conf.json` — mover config de bundle não pode arrastar CSP junto).
- Ask first: apagar `binaries/` existente; renomear/criar script Windows para `CARGO_TARGET_DIR`; qualquer toque em `.gitignore`.
- Never: copiar layout/comportamento de `talune-windows/apple/android` arquivados como verdade; commitar binário, token ou `CARGO_TARGET_DIR` absoluto; adicionar comentário novo em código Rust/TS (config JSON + shell script: só com aprovação do dono).

## Perguntas abertas

1. Dono aprova renumerar passos do `dev-talune.sh` ou prefere manter `[0/3]` com passo removido explicitado?
2. `CARGO_TARGET_DIR`: mover para script Windows (qual nome?) ou script Node condicional?
3. Apagar `src-tauri/binaries/taluned-win-*` legado no mac na primeira rodada ou só ignorar?
4. Vale criar `tauri.macos.conf.json` vazio/documental ou base limpa basta?
5. Como validar Windows sem máquina local: CI Windows existente cobre ou precisa job novo de inspect?
