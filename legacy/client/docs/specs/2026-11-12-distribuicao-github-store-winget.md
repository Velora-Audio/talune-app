# Spec: Distribuição desktop — GitHub, Homebrew, Winget e Store

- Data: 2026-11-12
- Status: proposta
- Autor: agente Zed, a pedido do dono
- Repo: `talune-client`
- Spec irmã: `2026-11-12-versionamento-por-base-e-artefatos-na-main.md`
  (versionamento, gate de custo, cron semanal)
- Skill: `spec-driven-development` (fases Specify; sem Plan/Tasks/Implement neste turno)

## 1. Contexto

O pacote 1.0 é desktop: Windows e macOS. Android, iOS e Android TV não são
empacotados e não há build mobile no repo. O estado verificado:

- Formatos: `.app` + `.dmg` no macOS (script ou `release-macos.yml`), cask
  Homebrew (modelo + cask local), MSI + NSIS nativos do Tauri, MSIX fora do
  Tauri via script + Windows SDK + assinatura, Flatpak adiado
  (`talune-client/docs/distribuicao.md:6-15`).
- Nenhum desses builds roda automaticamente; o release macOS é `workflow_dispatch`;
  Windows, MSIX e Flatpak são locais/manuais (`distribuicao.md:14-15`).
- CI só em `push` na `main` (`talune-client/.github/workflows/ci.yml:3-5`); macOS
  só por dispatch com trava de `main` (`release-macos.yml:4-26,72-77`).
- Cask modelo `version "1.0.0"` + `:no_check` + URL de release privado
  (`packaging/homebrew/talune.rb:2-5`); em repo privado o asset exige login e o
  brew não baixa sem URL pública (`docs/distribuicao-macos.md:102-105`).
- MSI/NSIS instalam em silêncio na Store com `/quiet` e `/S`
  (`docs/distribuicao.md:100-110`); sem assinatura há SmartScreen/restrição e o
  MSIX sem cert só vai em developer mode (`distribuicao.md:131-138`,
  `scripts/build-msix.ps1:164-166`).
- macOS ad-hoc abre com quarentena removida via `xattr`; notarização exige conta
  Apple e secrets `APPLE_*` (`docs/distribuicao-macos.md:161-178`).

Fatos externos usados (fornecidos na tarefa; não verificados localmente):
GitHub billing (Linux $0,006/min, Windows $0,010/min, macOS $0,062/min, Free
$12/mês); `schedule` só na default branch (`develop` hoje), mínimo 5 min, UTC;
Winget (`PackageIdentifier` `Publisher.Package`, `InstallerType` `msi`/`nullsoft`/
`msix`/`exe`, `InstallerUrl` + `InstallerSha256`, PR em `microsoft/winget-pkgs`,
validação baixa o instalador e falha `Error-Installer-Availability` sem URL
pública, gratuito); tap Homebrew (`brew tap user/repo` clona
`github.com/user/homebrew-repo` público, DMG em URL pública); Store com registro
individual gratuito desde set/2025 e aceite de MSI/NSIS Win32 (guia Tauri), sem
exigir MSIX.

## 2. Objetivo e não-objetivos

Objetivo: definir os canais de distribuição do 1.0, o que cada um exige, como
instalar via CLI, quanto custa manter e o que fazer no GitHub — sem escrever
workflows nesta spec.

Não-objetivos: implementar workflows, criar repos/contas, assinar, notarizar,
publicar, suportar mobile/Linux, ou propor código completo.

## 3. Matriz de canais (decisão)

| Canal | Formato | Papel | Custo/manutenção |
| --- | --- | --- | --- |
| MSI/NSIS | `Talune_<efetiva>_x64.msi`, `...-setup.exe` | Primário Windows; serve Winget + Store | Baixo; nativo Tauri (`build-windows.ps1:34`) |
| DMG | `Talune_<efetiva>_<arch>.dmg` | Primário macOS; alimenta o tap | Alto; runner macOS $0,062/min, 10–15 min |
| Homebrew tap público | cask `talune.rb` com `version/sha256/url` | CLI no macOS (requisito do dono) | Baixo após criado; repo público + PR por base |
| Winget | manifest `Publisher.Package` | CLI no Windows (recomendado primeiro) | Baixo; PR por release, gratuito |
| Microsoft Store | MSI/NSIS listado | Loja (recomendado depois) | Médio; conta + assinatura + submissão |
| MSIX | `Talune_<efetiva>.<build>_x64.msix` | Opt-in, fora do gate padrão | Alto; SDK + cert + script próprio |

## 4. Canais em detalhe

### 4.1 MSI/NSIS (primário Windows)

- Pré-requisitos: runner Windows, `npx tauri build --bundles msi,nsis`
  (`scripts/build-windows.ps1:34`), `CARGO_TARGET_DIR` fora de caminho com
  espaço (`build-windows.ps1:14-17`).
- URL pública: só exigida quando for alimentar Winget/Store; artifact interno
  basta para teste.
- Assinatura: sem cert instala com SmartScreen/restrição
  (`distribuicao.md:131-138`); Store/Winget pedem instalador confiável.
- CLI:
  `msiexec /i Talune_<efetiva>_x64.msi /quiet` e
  `Talune_<efetiva>_x64-setup.exe /S` (flags de silêncio conforme
  `distribuicao.md:100-110`; caminhos exatos de asset: não verificados além do
  padrão `bundle/msi|nsis` em `build-windows.ps1:44-58`).
- Manutenção: mínima; é o alvo nativo do `bundle.targets: "all"`
  (`src-tauri/tauri.conf.json:51-53` — citação por seção, linha exata: não
  verificada além de `version` em `:4`).

### 4.2 DMG (primário macOS)

- Pré-requisitos: runner `macos-14` ou Mac com Xcode CLT, Node 22, Rust
  (`scripts/build-mac.sh:55-66`); universal ou por arch
  (`release-macos.yml:4-14`, `build-mac.sh:23-48`).
- Versão do bundle lida do `tauri.conf.json` (`build-mac.sh:112`); DMG e `.app`
  localizados por `find` com falha dura (`build-mac.sh:104-109`).
- Assinatura: hoje ad-hoc + `xattr -dr com.apple.quarantine` no cask e no guia
  manual (`distribuicao-macos.md:146-157` — instalação sem brew; notarização com
  `APPLE_*` em `distribuicao-macos.md:161-178`).
- CLI sem brew (verificado em `distribuicao-macos.md:149-157`): `hdiutil attach`,
  `ditto` para `/Applications`, `hdiutil detach`, `xattr -dr`, `open`.
- Manutenção: alta por custo de runner; por isso fica sob o gate da spec irmã.

### 4.3 Homebrew tap (CLI no macOS, recomendado)

- Recomendação: tap público `homebrew-talune` (nome proposto; repo ainda não
  existe: não verificado) como caminho primário de CLI; cask local do
  `build-mac.sh` (`dist/homebrew/talune.rb`) como fallback de dev.
- Publicação: copiar o cask gerado (com SHA real, sem `:no_check`, URL pública)
  para `Casks/talune.rb` do tap a cada mudança de base. O cask usa a **versão
  efetiva**; a tag `v<base>` continua sendo a promessa pública, e o
  `tauri.conf.json` commitado fica na base (a efetiva entra no build, spec
  irmã).
- Instalação CLI: `brew tap <user>/talune` (clona
  `github.com/<user>/homebrew-talune`; fato fornecido) e
  `brew install --cask <user>/talune/talune`; atualização via `brew upgrade`.
  Comandos exatos do tap final: não verificados até o repo existir.
- Manutenção: baixa; um commit por base + SHA impresso pelo script.

### 4.4 Winget (CLI no Windows, recomendado primeiro)

- Manifest com `PackageIdentifier` no formato `Publisher.Package`,
  `InstallerType` `msi` ou `nullsoft` (MSI/NSIS primários; `msix`/`exe` também
  existem — fato fornecido), `PackageVersion` = efetiva, `InstallerUrl` pública
  + `InstallerSha256`; submissão por PR em `microsoft/winget-pkgs`.
- A validação baixa o instalador; URL privada falha com
  `Error-Installer-Availability` (fato fornecido). Asset de repo privado não
  serve.
- Instalação CLI: `winget install --id <Publisher>.<Package> -e`
  (identificador final ainda não existe: não verificado).
- Custo: gratuito; manutenção de um PR por release. Recomendado antes da Store
  por não exigir conta pagável nem processo de loja.

### 4.5 Microsoft Store (depois do Winget)

- Registro individual gratuito desde set/2025 (fato fornecido; empresa pode ter
  taxa: verificar no Partner Center — não verificado).
- O guia Tauri para a Store publica Win32 (MSI/NSIS), não exige MSIX; o
  instalador precisa ser assinado e instalar em silêncio (`/S`, `/quiet` —
  verificado em `distribuicao.md:100-110`); config alternativa da Store em
  `src-tauri/tauri.microsoftstore.conf.json` (existência verificada por
  listagem; conteúdo: não verificado).
- Sem conta/assinatura, a Store fica bloqueada; MSI/NSIS + Winget cobrem a
  distribuição até lá.

### 4.6 MSIX (opt-in, fora do gate)

- Só se o dono pedir o formato. Exige Windows SDK (`MakeAppx`, `signtool` em
  `build-msix.ps1:43-66`), `Publisher` igual ao subject do certificado
  (`distribuicao.md:91-94`), versão de 4 partes (`build-msix.ps1:117-123`) e
  layout via MSI ou `target/release` + sidecar (`build-msix.ps1:74-107`).
- Sem certificado: `unsigned`, só developer mode
  (`build-msix.ps1:164-166`). Job separado, nunca no gate padrão.

## 5. GitHub Actions

- Política: main-only mantida (`ci.yml:3-5`); `release-macos.yml` segue como
  dispatch até o novo fluxo provar 2–3 releases.
- Custo por runner (fatos fornecidos): Linux $0,006/min, Windows $0,010/min,
  macOS $0,062/min; Free $12/mês. macOS de 10–15 min ≈ $0,62–0,93; Windows ≈
  $0,10; artefatos em todo push consomem os $12 em ~12–17 pushes. Durações reais:
  não verificadas; usar os primeiros runs como medição.
- Gate (spec irmã, sem repetir a implementação): `resolve-version` + testes
  sempre; `package-*` só sob base-mudou, trailer, cron >7 dias ou dispatch; MSIX
  só opt-in.
- Cron semanal: arquivo na default branch (`develop` hoje; fato informado, não
  verificado). Se o arquivo não estiver na default, o `schedule` não roda. O run
  faz checkout da `main`, resolve a versão pelo commit de base e consulta a API
  de Actions do último sucesso; sem novidade ou com ≤7 dias, sai sem buildar.
  Sem push na `main`, sem loop. Permissões mínimas: `contents: read` (checkout —
  padrão atual nos workflows) + `actions: read` (consulta de idade).
- Secrets e variáveis (só nomes já verificados no repo + propostos):
  `TALUNE_REPOS_TOKEN` (verificado em `ci.yml:47-67` e `release-macos.yml`),
  `APPLE_*` para notarização (`distribuicao-macos.md:161-178`), certificado MSIX
  só no opt-in (nomes a definir na implementação), `TALUNE_DMG_URL`
  (verificado em `build-mac.sh:120-124`), `TALUNE_TAP_REPO` e
  `TALUNE_VERSION_BASE` (override de dispatch — propostos, ainda não existem).

## 6. Blocker central e recomendação

Blocker: os repos são privados; Winget e Homebrew exigem instalador em URL
pública (Winget falha `Error-Installer-Availability`; brew não baixa sem login —
`distribuicao-macos.md:102-105`). Opções:

1. Repo público `talune-releases` com os assets versionados (recomendado):
   um repo, URLs estáveis, serve Winget + tap + Store sem expor código.
2. Tornar públicos só os attachments de release no repo atual: acopla
   distribuição ao repo de código; rejeitado.
3. Hospedagem externa (Pages/R2/S3): mais peças móveis para um amador;
   rejeitado como primeiro passo.

Recomendação: (1). Sem ela, Winget/tap ficam em modo local/artifact e só
MSI/NSIS + DMG diretos funcionam.

## 7. Checklist do que fazer no GitHub

- [ ] Criar repo público de assets (`talune-releases`, nome proposto) e publicar
  o primeiro MSI/NSIS + DMG com SHA.
- [ ] Criar repo público do tap (`homebrew-talune`, nome proposto) com
  `Casks/talune.rb` gerado pelo CI.
- [ ] Submeter/atualizar PR no `microsoft/winget-pkgs` por release (só após URL
  pública + SHA).
- [ ] Criar conta individual na Store (gratuita — fato fornecido) quando quiser a
  loja; confirmar taxa de empresa no Partner Center se aplicável.
- [ ] Secrets: garantir `TALUNE_REPOS_TOKEN` com leitura nos irmãos
  (uso atual em `ci.yml:47-67`); adicionar cert MSIX só se opt-in; `APPLE_*` só
  se notarizar.
- [ ] Variáveis: `TALUNE_TAP_REPO`, `TALUNE_DMG_URL`, override
  `TALUNE_VERSION_BASE` (propostas).
- [ ] Cron semanal na default branch (`develop` hoje) com
  `contents: read` + `actions: read`; não mudar a default para `main` sem ADR.
- [ ] `version.json` com `{"base": "1.0.0"}` na `main` do cliente (spec irmã).

## 8. Casos de erro

| Caso | Sintoma | Saída esperada |
| --- | --- | --- |
| URL privada no Winget/tap | manifest/cask aponta para asset de repo privado | falha local antes do PR; no Winget, `Error-Installer-Availability` |
| Tap sem repo público | `brew tap` não clona | documentar como não-suportado até o item 7 existir |
| Store sem assinatura | MSI/NSIS `unsigned` | bloqueado na submissão; distribuição segue por Winget/direto |
| MSIX sem SDK/cert | `MakeAppx`/`signtool` ausente (`build-msix.ps1:43-66`) | job opt-in falha com mensagem de SDK; sem cert, artifact `unsigned` |
| Cron fora da default | arquivo em `main` com default `develop` | `schedule` nunca dispara; mover para `develop` |
| Cron sem `actions: read` | API de runs nega | cron aborta sem buildar; push CI unaffected |
| Runner sem minutos | `package-macos` cancela | re-disparo por dispatch; testes continuam válidos |

## 9. Migração e compatibilidade

1. Nada muda no `ci.yml` de push até `version.json` + `resolve-version`
   existirem (spec irmã, modo observação).
2. Tap e `talune-releases` nascem vazios com um cask/manifest de `1.0.0` de
   prova (`unsigned`/`ad-hoc` permitido, marcado).
3. Winget e Store entram um release depois, só com URL pública + SHA reais.
4. MSIX nunca bloqueia MSI/NSIS; DMG nunca bloqueia o CI barato.

## 10. Testes sem gastar minutos

- Validar forma do cask (sem `:no_check`, `sha256` de 64 hex, URL pública com a
  efetiva) e do manifest Winget (URL pública + SHA) sem baixar nada.
- Simular o gate do cron (≤7 dias / >7 dias / mesmo SHA) offline.
- `workflow_dispatch` de prova gera MSI/NSIS + DMG `unsigned`/`ad-hoc` sem tag.
- Registrar custo real dos primeiros `package-*` e revisar a tabela da seção 5.

## 11. Questões restantes para o dono

1. Nomes dos repos públicos (`talune-releases`, `homebrew-talune`) e org/usuário.
2. `Publisher` final e identificador `Publisher.Package` do Winget.
3. Conta Store individual agora ou só Winget no 1.0?
4. Certificado (autoassinado/pago/Store) e se MSIX opt-in vive ou morre.
5. Confirmar cron na `develop` com checkout da `main`, sem trocar a default.

## 12. Alternativas descartadas

- MSIX como primário: SDK + cert + script próprio sem ganho sobre MSI/NSIS.
- Flatpak agora: engine Linux ausente (`distribuicao.md:112-122`).
- Tap privado ou cask só local: não atende CLI instalável fora da máquina.
- Artefatos em todo push: $12 em ~12–17 pushes; gate resolve.
- Mudar default para `main` só pelo cron: quebra o fluxo
  feature → develop → staging → main (`../AGENTS.md:182`).

## 13. Critérios de sucesso

- [ ] MSI/NSIS instalam com `/quiet` e `/S`; DMG instala via `hdiutil/ditto/xattr`.
- [ ] `brew install --cask` funciona a partir do tap público; fallback local
  documentado.
- [ ] `winget install` funciona a partir de URL pública + SHA.
- [ ] Conta/loja decidida; sem assinatura, nada promete Store.
- [ ] CI main-only mantido; custo por push auditável; cron sem loop.
