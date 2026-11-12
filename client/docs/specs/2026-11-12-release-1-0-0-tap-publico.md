# Spec: Release 1.0.0 macOS via tap público (executado)

- Data: 2026-11-12
- Status: executado
- Autor: agente Zed, a pedido do dono ("faz ai bro")
- Repo: `talune-client`
- Spec proposta: `2026-11-12-distribuicao-github-store-winget.md` (§6, opção 1)
- Skill: `documentation-and-adrs` (registro do executado; sem ADR: nenhum
  desenho estrutural mudou)
- Renomeação em 2026-11-12: `homebrew-talune` → `talune-app`. É o mesmo repo
  (o release `v1.0.0` e o DMG seguiram com ele); agora é a casa pública de
  todos os binários, e o tap usa URL explícita por estar fora do padrão
  `homebrew-*`. Comandos abaixo já refletem o nome novo.

## 1. Contexto

A spec proposta previa um repo público `talune-releases` para hospedar os
assets (MSI/NSIS + DMG) porque Winget e Homebrew exigem URL pública e os repos
de produto são privados. O executado trocou o repo dedicado pelo próprio tap:
o `Velora-Audio/homebrew-talune` já é público e hospeda o DMG no próprio
release, então uma URL pública existe sem peça nova. Windows/Winget/Store
seguem na spec proposta; nada dela muda para Windows.

Estado antes da execução:

- `talune-client` com `CHANGELOG.md` `[1.0.0] - 2026-11-11` na `main`
  (`f39fe81`) e na `develop`; nenhuma tag `v1.0.0` existia.
- Tap público com `Casks/talune.rb` em `version "1.0.0"`, `sha256
  fe8fbd37…` (igual ao DMG local), `url` versionada com `v#{version}` e
  `depends_on macos: :sonoma`; `brew audit --cask
  velora-audio/talune/talune` limpo. Só faltava o release com o DMG.
- `docs/distribuicao-macos.md` dizia que o release "ainda não existe" e
  listava pendências do cask já resolvidas no tap.
- `README.md` do tap dizia "tap privado" e pedia token; falso desde que o
  tap foi tornado público.
- `packaging/homebrew/talune.rb` (modelo) apontava para releases do
  `talune-client` (privado), com `:no_check`, `depends_on macos: ">=
  :sonoma"` (forma que o audit reprova) e dois caminhos `zap` fora do
  identificador do bundle.

## 2. O que foi executado

Tag no repo de produto, release no tap (repos distintos, mesma tag):

```bash
cd ~/Developer/Talune/talune-client
GIT_EDITOR=true git tag v1.0.0 main
git push origin v1.0.0
gh release create v1.0.0 \
  "src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/Talune_1.0.0_aarch64.dmg" \
  --repo Velora-Audio/talune-app \
  --title "Talune 1.0.0" \
  --notes "Instalador macOS (Apple Silicon, macOS Sonoma+). Build ad-hoc sem assinatura Apple: o cask remove a quarentena via xattr no postflight. SHA256 fe8fbd373b7f1a928fb9345a753a164d1300b5bcf07a44ba12b9a046cb157021."
```

A tag aponta para a `main` (`f39fe81`, "Promove staging para main: login +
gate macos-bridge"), não para a `develop`: release sai da `main`, e o commit
extra da `develop` (`b4bf9bd`, só docs) não entra no binário. O DMG já gerado
(`5,3 MB`, `aarch64`) teve o SHA-256 conferido contra o cask antes do anexo.

Verificação:

```bash
gh release view v1.0.0 --repo Velora-Audio/talune-app --json tagName,assets
```

Asset `Talune_1.0.0_aarch64.dmg` com `state: uploaded` e digest igual ao do
cask. Instalação sem token e sem login:

```bash
brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app
brew install --cask talune
```

## 3. Estado final

| Peça | Estado |
| --- | --- |
| Tag `v1.0.0` no `talune-client` | existe, em `f39fe81` |
| Release `v1.0.0` no `talune-app` | existe, com o DMG |
| `Casks/talune.rb` | `version`, `sha256` e asset batem; audit limpo |
| `tauri.conf.json` | `version: 1.0.0`, bate com cask e tag |
| Gatekeeper | build ad-hoc; `postflight_steps` roda `xattr -dr com.apple.quarantine` (`must_succeed: false`); sem notarização, o primeiro start pode pedir Abrir mesmo assim |
| Token do amigo | nenhum: tap e release públicos, download anônimo |
| `TALUNE_REPOS_TOKEN` | segue só no CI do cliente (secret existe desde 12/nov); brew não usa |

## 4. Alinhamentos nesta mudança

- `docs/distribuicao-macos.md`: seção do tap reescrita no executado
  (release existe, comandos de instalação, verificação); subseção de
  pendências do cask removida (audit limpo, URL versionada).
- `packaging/homebrew/talune.rb`: URL passa a apontar para o release do tap,
  `depends_on macos: :sonoma` na forma aprovada e `zap` igual ao cask
  auditado. O `sha256 :no_check` do modelo continua: o SHA real sai do
  `scripts/build-mac.sh` a cada build.
- `README.md` do tap: reescrito como público (instalação, atualização,
  Gatekeeper, processo de release). Commit próprio no tap.
- `docs/status.md`: entrada desta release.

## 5. Processo da próxima release (dono)

1. `develop → staging → main` no ciclo normal; `CHANGELOG.md` com a entrada
   da versão na `main`.
2. Gerar o DMG (`scripts/build-mac.sh`) e conferir o SHA-256.
3. Atualizar `version` e `sha256` em `Casks/talune.rb` no tap (nome do asset
   exatamente o gerado pelo Tauri).
4. `git tag vX.Y.Z main && git push origin vX.Y.Z` no cliente.
4. `gh release create vX.Y.Z <dmg> --repo Velora-Audio/talune-app`
   com o DMG anexado (MSI/NSIS/MSIX entram no mesmo release quando existirem).
6. `brew tap velora-audio/talune-app https://github.com/Velora-Audio/talune-app
   && brew install --cask talune` numa máquina limpa para validar.

Só o dono cria tag e release (regra do workspace). Docs desta mudança vivem
na `develop` e sobem no próximo ciclo; a tag 1.0.0 não as contém e o binário
não depende delas.

## 6. Fora do escopo

- Notarização (conta Apple + secrets `APPLE_*`): segue opt-in no
  `release-macos.yml`.
- Windows (MSI/NSIS, Winget, Store, MSIX): nada muda; spec proposta vigente.
- Build universal: o 1.0.0 é só `aarch64`; `x86_64` entra quando houver
  demanda, com o nome de asset correspondente no cask.
