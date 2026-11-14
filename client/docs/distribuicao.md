# Distribuição desktop

O pacote 1.0 é **desktop**: Windows e macOS. Android, iOS e Android TV não são
empacotados nesta release e não há build mobile no repositório.

| Formato | Plataforma | Estado | Como gerar |
| --- | --- | --- | --- |
| `.app` + `.dmg` | macOS | pronto | `./scripts/build-mac.sh` ou `release-macos.yml` |
| Homebrew cask | macOS | pronto (modelo + cask local com SHA) | `build-mac.sh` gera `dist/homebrew/talune.rb` |
| MSI + NSIS | Windows | pronto (alvo nativo do Tauri) | `scripts/build-windows.ps1` ou `release-windows.yml` |
| MSIX | Windows | fora do Tauri; script + Windows SDK + assinatura | `scripts/build-msix.ps1` |
| Flatpak | Linux | não viável agora (engine Linux ausente) | ver seção Flatpak |

Nenhum desses builds roda automaticamente. O CI roda só em `push` na `main`; os
releases macOS e Windows são `workflow_dispatch`. MSIX e Flatpak são
locais/manuais.

## macOS

O passo a passo completo está em [distribuicao-macos.md](distribuicao-macos.md).
Resumo:

```bash
./scripts/build-mac.sh --universal
brew install --cask ./dist/homebrew/talune.rb
```

Saída:

```text
src-tauri/target/<alvo>/release/bundle/macos/Talune.app
src-tauri/target/<alvo>/release/bundle/dmg/Talune_<versão>_<arch>.dmg
dist/homebrew/talune.rb
```

O cask publicado vive no repo público `Velora-Audio/talune-app`, com o SHA-256
real do DMG 1.0.0. Estado e pendências em [distribuicao-macos.md](distribuicao-macos.md#repo-público-de-binários-antes-tap-homebrew-talune).

## Windows

### MSI e NSIS (nativo)

O Tauri 2 gera MSI (WiX) e NSIS no Windows; ambos já estão habilitados por
`bundle.targets: "all"` em `src-tauri/tauri.conf.json`. O sidecar é isolado em
`src-tauri/tauri.windows.conf.json` (`externalBin` + `beforeBundleCommand`).

```powershell
npm ci
npm run check
npm run test
npm run build:sidecar
npx tauri build --bundles msi,nsis
```

O `build:sidecar` compila o `taluned-win` e copia para `src-tauri/binaries/`
(ignorado pelo git): sem ele o `tauri-build` falha com recurso ausente, em
máquina nova e no CI.

Saída, em `src-tauri/target/release/bundle` (ou em `$env:CARGO_TARGET_DIR/release/bundle`):

```text
msi/Talune_1.0.0_x64_en-US.msi
nsis/Talune_1.0.0_x64-setup.exe
```

O script `scripts/build-windows.ps1` faz o gate e o build. Como o caminho do repo
tem espaço (`D:\Velora Audio`), ele usa `CARGO_TARGET_DIR=C:/tleng/tauri-build`
para não quebrar o `windres` do toolchain GNU.

```powershell
.\scripts\build-windows.ps1
```

O `release-windows.yml` faz o mesmo no runner `windows-2022` por dispatch na
`main`: checkout dos quatro repos, gate (`check`, `test`, engine), build
`msi,nsis`, artifact e anexo direto no release do `talune-app` com o secret
`TALUNE_RELEASE_TOKEN` (só o dono cria; `TALUNE_REPOS_TOKEN` só lê os irmãos).
Para a 1.0.0, dispare com `tag: v1.0.0`, `protocol_ref: v1.23.0`, `core_ref:
v1.0.0` e `audio_ref: v1.0.0`.

### MSIX

**O Tauri não gera MSIX.** Ele gera MSI e NSIS. MSIX é um pacote separado, feito
com `MakeAppx.exe` (Windows SDK) a partir de um `AppxManifest.xml`, e precisa de
assinatura para instalar em máquina normal.

O script `scripts/build-msix.ps1`:

1. extrai o layout do MSI com `msiexec /a` (ou cai no `target/release` +
   sidecar se o MSI não existir);
2. copia exe, `taluned-win.exe`, DLLs e os assets do Microsoft Store
   (`StoreLogo.png`, `Square150x150Logo.png`, `Square44x44Logo.png`);
3. substitui `__PUBLISHER__`, `__VERSION__`, `__EXECUTABLE__` e `__ARCH__` no
   modelo `packaging/msix/AppxManifest.xml`;
4. roda `MakeAppx pack`;
5. se `-CertificatePath` for informado, assina com `signtool`.

```powershell
# depois de npx tauri build
.\scripts\build-msix.ps1 -Publisher "CN=Talune"
```

O `Publisher` do manifesto **precisa** ser igual ao subject do certificado. Sem
certificado, o MSIX sai sem assinatura e só instala em developer mode com um
certificado autoassinado confiável. Para a Microsoft Store, use o Publisher do
Partner Center.

O `MakeAppx.exe` e o `signtool.exe` vêm do Windows SDK (`Windows Kits\10\bin`).
Este script não foi validado nesta máquina porque o Windows SDK não está
instalado; ele falha cedo com mensagem clara se as ferramentas faltarem.

### Microsoft Store (alternativa ao MSIX)

O guia oficial do Tauri para a Microsoft Store publica o app como **Win32**
(MSI ou NSIS), não como MSIX:

```powershell
npx tauri build --config src-tauri/tauri.microsoftstore.conf.json
```

O config força `webviewInstallMode: offlineInstaller`. Na Store, o NSIS instala
com `/S` e o MSI com `/quiet`. O instalador precisa ser assinado.

## Atualização automática (checklist de release)

1. Dispare `release-windows` e `release-macos` na `main` com a mesma `tag`
   (`vX.Y.Z` no `talune-app`); cada um sobe os instaladores, os artefatos do
   updater (`.nsis.zip`/`.msi.zip`/`.app.tar.gz` + `.sig`) e o fragmento da
   própria plataforma (`latest-windows.json` / `latest-darwin.json`).
2. Confira que o `updater-manifest.yml` rodou (dispara sozinho ao concluir
   os dois; aceite `workflow_dispatch` com a `tag` se algum falhar) e que o
   `latest.json` do release tem as cinco chaves: `windows-x86_64` (aponta
   para o NSIS, fallback), `windows-x86_64-nsis`, `windows-x86_64-msi`,
   `darwin-aarch64` e `darwin-x86_64` (ambas para o mesmo `.app.tar.gz`
   universal). Cada instalação atualiza pelo mesmo tipo de instalador.
3. Quem está na 1.1.0 (sem updater) migra instalando manualmente a primeira
   versão com updater, uma vez; dali em diante o app se atualiza sozinho.
   Quem está no MSI recebe o MSI (chave `windows-x86_64-msi`); o MSI é
   per-machine e exige admin/UAC na atualização, enquanto o NSIS é
   por-usuário (`currentUser`, sem elevação).
4. macOS sem admin em `/Applications`: o updater não escreve em pasta de
   outro dono — documentado como limitação; com o app em `/Applications`
   (instalação com admin), a atualização roda normal.
5. Quando a primeira versão com updater for publicada, aplique
   `auto_updates true` no cask em `Velora-Audio/talune-app` para o Homebrew
   não brigar com o updater interno.

## Flatpak

O Tauri tem guia oficial de Flathub, mas o Flatpak é montado a partir do `.deb`
do app (`npx tauri build --bundles deb`) e de um manifesto `flatpak-builder`.

Neste repositório, o cliente Linux compila, mas **não tem engine**: em
`src-tauri/src/engine.rs`, fora de Windows e macOS, `request` devolve
`engine_unavailable`. O README da raiz diz que Linux entra depois, com repo
próprio, quando houver a primeira fatia de áudio.

Então não empacotamos Flatpak agora: o resultado seria uma UI sem reprodução.
Quando o áudio Linux existir, o caminho é o guia do Tauri:

- runtime `org.gnome.Platform` (inclui WebKitGTK) e SDK `org.gnome.Sdk`;
- `finish-args`: `--socket=wayland`, `--socket=fallback-x11`, `--device=dri`,
  `--share=ipc`;
- `.desktop` com `MimeType=x-scheme-handler/tidal` para o deep link;
- `flatpak-builder --force-clean --user --disable-cache --repo flatpak-repo ...`.

## Assinatura

- macOS: o build é ad-hoc/sem assinatura; o cask remove a quarentena com
  `xattr`. Notarização exige Apple Developer ID (`APPLE_*`).
- Windows: MSI/NSIS/MSIX sem assinatura disparam SmartScreen/instalação
  restrita. A Store exige assinatura. O `build-msix.ps1` assina se receber um
  `.pfx`.
- Linux/Flatpak: assinatura GPG do repositório é etapa do Flathub.
