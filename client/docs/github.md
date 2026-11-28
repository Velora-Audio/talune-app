# GitHub — operação do monorepo

Atualizado em 2026-11-26. O código e os workflows vivem no monorepo
`Velora-Audio/velora-audio`; o `talune-app` é o canal público de binários e do
updater.

## Fluxo

- `main` é a única branch de integração. PR de branch curta; squash no merge.
- `.github/workflows/ci.yml` roda em PR (Linux) e em push na `main`
  (Windows/macOS por filtro de caminho).
- `.github/workflows/release.yml` dispara por tag `v*` (ou
  `workflow_dispatch` com a tag). Windows e macOS buildam o mesmo SHA; um job
  `manifest` remonta o `latest.json`.
- Nenhum workflow faz checkout de repo irmão; não existe `TALUNE_REPOS_TOKEN`.

## Secrets

| Secret | Uso |
| --- | --- |
| `TALUNE_RELEASE_TOKEN` | PAT fine-grained com `Contents: Write` no `talune-app`; só o release usa |
| `TAURI_SIGNING_PRIVATE_KEY` / `_PASSWORD` | assinatura do updater |
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | assinatura macOS opcional |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | notarização opcional |
| `TALUNE_LASTFM_API_KEY`, `TALUNE_LASTFM_API_SECRET` | compilados no sidecar Windows |

Nenhum segredo em commit, doc, log ou issue.

## Canais

| Canal | Instalação | Observação |
| --- | --- | --- |
| MSI/NSIS | `msiexec` / `*-setup.exe` | alvo nativo do Tauri; release no `talune-app` |
| Homebrew | `brew install --cask talune` | DMG; cask com `xattr` no postflight |
| Winget | manifest MSI/NSIS | depende de asset público e SHA |
| Microsoft Store | MSIX | opcional; exige Windows SDK/certificado |

O repositório de código é privado; o `talune-app` precisa continuar público para
Homebrew/Winget baixarem os assets.

## Checklist

- [x] Workflows consolidados na raiz.
- [x] Release por tag `v*` com Windows e macOS no mesmo SHA.
- [x] `latest.json` montado a partir dos fragmentos das plataformas.
- [x] Sem `TALUNE_REPOS_TOKEN`; só `TALUNE_RELEASE_TOKEN` no `talune-app`.
- [ ] Primeiro release do monorepo com tag `vX.Y.Z` e os dois jobs verdes.
- [ ] Confirmar o token de release no repositório do monorepo.
- [ ] Publicar MSI/NSIS/DMG no `talune-app` e validar o updater.
- [ ] Avaliar Winget/Store/MSIX depois do primeiro release.
