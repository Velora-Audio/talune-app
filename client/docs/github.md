# GitHub: o que precisa ser feito

Este doc é o checklist operacional do GitHub para o pacote desktop 1.0. As
decisões de versão estão nas specs
[2026-11-12-versionamento-por-base-e-artefatos-na-main.md](specs/2026-11-12-versionamento-por-base-e-artefatos-na-main.md)
e
[2026-11-12-distribuicao-github-store-winget.md](specs/2026-11-12-distribuicao-github-store-winget.md).

## Estado atual

- Repos privados. A default branch dos repos de código é `develop`; a da raiz é
  `main`.
- O CI roda só em `push` na `main`; o release macOS é `workflow_dispatch`.
- O `talune-client` **não tem** o secret `TALUNE_REPOS_TOKEN`; os jobs `rust` e
  `engine` falham no checkout dos irmãos. O `talune-core` tem.
- Não existe manifest Winget nem conta na Store. O repo público de binários
  `Velora-Audio/talune-app` (antes tap `homebrew-talune`) existe desde 2026-11-12.

## Custo de Actions (fatos)

| Runner | USD/min |
| --- | --- |
| Linux 2-core | $0,006 |
| Windows 2-core | $0,010 |
| macOS 3/4-core | $0,062 |

O GitHub Free inclui **$12/mês de compute** (valor em dólar). macOS custa ~10x
Linux: uma build de 10–15 min custa ~$0,62–0,93; Windows ~$0,10. Artefatos em
todo push consomem os $12 em ~12–17 pushes.

Política recomendada: `resolve-version` + testes em todo push da `main`;
artefatos (DMG, MSI/NSIS, cask) só quando a base muda, quando o commit traz o
trailer `Release-Artifacts: dmg+msix`, ou no cron semanal com último build
> 7 dias. MSIX fica opt-in.

## Cron semanal: a pegadinha da default branch

O evento `schedule` do GitHub roda **só na default branch** e só se o workflow
existir nela. Hoje a default é `develop`, não `main`.

- O cron deve morar na `develop` e fazer checkout da `main`; o build é do
  conteúdo da `main`, não da `develop`.
- O job precisa de `actions: read` para consultar o último run bem-sucedido e
  pular se o build tiver ≤ 7 dias (evita build sem novidade).
- O cron não faz push, então não existe loop.
- Mudar a default para `main` só para o cron quebra o fluxo
  feature → develop → staging → main; não fazer sem ADR.

## Canais e o que cada um exige

| Canal | Instalação CLI | URL pública | Conta/assinatura |
| --- | --- | --- | --- |
| MSI/NSIS | `msiexec /i ...` / `...-setup.exe /S` | só para Winget/Store | não |
| Homebrew tap | `brew tap <user>/talune` + `brew install --cask <user>/talune/talune` | sim (DMG) | não |
| Winget | `winget install --id <Publisher>.<Package> -e` | sim (MSI/NSIS) | não; gratuito |
| Microsoft Store | pela loja | sim (instalador) | individual grátis desde set/2025; assinatura |
| MSIX | `Add-AppxPackage` | sim | Windows SDK + certificado |

**Blocker central:** repo privado. Asset de release privado não é baixável pelo
Winget (`Error-Installer-Availability`) nem pelo Homebrew. A recomendação é um
repo público só de assets, `talune-releases`, com MSI/NSIS/DMG e SHA; o código
continua privado.

## Secrets e variáveis

- `TALUNE_REPOS_TOKEN` — **obrigatório agora**. PAT fine-grained com
  `Contents: Read` em `talune-protocol`, `talune-core` e `talune-audio`.
  Cadastrar em `Settings → Secrets and variables → Actions` do
  `talune-client`.
- `TALUNE_DMG_URL` — URL pública do DMG para o cask (o `build-mac.sh` já lê).
- `TALUNE_TAP_REPO` — repo do tap (proposto).
- `TALUNE_VERSION_BASE` — override de `workflow_dispatch` (proposto).
- `APPLE_*` — só se notarizar o DMG.
- Certificado MSIX — só se o MSIX opt-in viver.

Nenhum segredo em commit, doc, log ou chat.

## Checklist

- [ ] Cadastrar `TALUNE_REPOS_TOKEN` no `talune-client` e deixar `rust`/`engine`
      verdes na `main`.
- [ ] Decidir o gate de artefatos: base/trailer + cron > 7 dias (recomendado)
      ou artefato em todo push (caro).
- [ ] Confirmar `version.json` com `{"base": "1.0.0"}` e o conteúdo mínimo.
- [x] Repo público de binários e cask: `Velora-Audio/talune-app` (antes
      `homebrew-talune`), com o DMG 1.0.0 anexado ao release `v1.0.0`.
- [ ] Publicar o primeiro MSI/NSIS + DMG público com SHA.
- [ ] Criar o manifest Winget (`Publisher.Package`, `InstallerType: msi` ou
      `nullsoft`, URL + SHA) e abrir o PR em `microsoft/winget-pkgs`.
- [ ] Decidir Store agora ou só Winget no 1.0; se Store, abrir conta individual
      gratuita e assinar o instalador.
- [ ] Decidir se MSIX opt-in vive; se sim, Windows SDK + certificado.
- [ ] Confirmar cron na `develop` com checkout da `main` e `actions: read`.
- [ ] Criar as tags do dono: `v1.23.0` no protocolo; `v1.0.0` em core, áudio e
      cliente, depois do CI verde.
- [ ] Rodar `release-macos` por dispatch depois do secret para validar o DMG.

## O que eu consigo fazer daqui

- Consigo cadastrar o secret no repo (você é admin) se você autorizar, mas não
  consigo criar o PAT nem passar token por chat.
- Consigo criar os repos públicos de assets/tap se você autorizar o nome e a
  org; eles precisam ser públicos para o CLI funcionar.
- Consigo abrir o PR do Winget depois que o instalador público e o SHA
  existirem.
- Não consigo abrir a conta da Microsoft Store por você.
