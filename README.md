# Velora Audio

> Repositório privado: https://github.com/Velora-Audio/velora-audio

Cliente TIDAL third-party com UI Svelte 5 sobre Tauri 2, núcleo Rust portátil e
áudio nativo por plataforma.

## Repositórios

A raiz é um repo meta com `AGENTS.md`, `README.md`, `.agents` e
`skills-lock.json`. Os repos de produto ficam dentro dela e são ignorados pelo
Git da raiz.

| Repo | Papel |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | auth, catálogo, biblioteca, fila, decode, transporte (`talune-engine-pipe`) e despacho do engine (`talune-engine-dispatch`) |
| `talune-audio` | áudio nativo: sidecar WASAPI, DPAPI, armazenamento de segredo e CoreAudio |
| `talune-design` | tokens, UI/UX, tipografia e assets |
| `talune-client` | cliente Svelte 5 + Tauri 2: shell, UI, empacotamento e áudio nativo de mobile |
| `talune-windows` | arquivamento: engine WASAPI e app WinUI 3 antigo |
| `talune-apple` | arquivamento: CoreAudio e apps SwiftUI antigos |
| `talune-android` | arquivamento: docs de Media3; sem código de app |
| `labs` | acervo de pesquisa: catálogo de libs/licenças e refs (ignorado pelo Git) |

Linux entra depois, com repo próprio quando houver a primeira fatia de áudio
(ALSA/PipeWire). Até lá, fica no roadmap sem pasta.

## Modelo

```
talune-protocol
      │
      ├── talune-core       domínio Rust portátil, transporte e despacho do engine
      └── talune-audio      sidecar, segredos e CoreAudio

talune-core ─────┐
talune-audio ────┼── talune-client   Svelte 5 + Tauri 2
talune-design ───┘
```

O cliente pina uma versão do core, do áudio e do protocolo. Atualização é bump
de tag, não sincronização de branch.

## Começo

Abra esta pasta no Zed. Leia [AGENTS.md](AGENTS.md) e depois
`talune-core/docs/route.md`.

```powershell
cd talune-core
.\workspace\bootstrap.ps1
```

## Regras

- UI em Svelte 5 sobre Tauri 2 em todos os alvos, com o WebView do sistema.
- Rust no núcleo, no contrato, no transporte do engine, no áudio e no shell
  Tauri.
- Nenhum segredo em commit, log ou fixture.
- Nenhum bypass de DRM.
- Nenhum código GPL/AGPL no produto.
- Commits atômicos e Conventional Commits.

## Estado

Fase ativa: 3 — shell do cliente 0.1. Os cinco alvos são Windows 11, macOS 13+,
Android, iOS 16.4+ e Android TV.

- `talune-core`: funcional; auth, catálogo, biblioteca, fila, decode, CLI e
  transporte do engine. O despacho portátil entra em `talune-engine-dispatch`.
- `talune-protocol`: contrato 0.10.0/wire 1.12 com schema, fixtures e validação
  no CI.
- `talune-audio`: ativo; sidecar WASAPI, servidor do pipe, DPAPI, armazenamento
  de segredo e CoreAudio extraídos. Falta remontar o daemon e validar CoreAudio
  em macOS.
- `talune-client`: ativo; scaffold Svelte 5 com Vite, shell Tauri 2 e tokens.
  As telas estão vazias e o composition root do engine é o próximo passo.
- `talune-windows`: congelado; o engine WASAPI serve de referência e o app
  WinUI 3 fica arquivado.
- `talune-apple`: congelado; CoreAudio extraído e apps SwiftUI arquivados.
- `talune-android`: congelado; só docs, sem código de app.
- Linux: roadmap, sem repo até a primeira fatia de áudio.


## Versões

Cada repo publica `vX.Y.Z` e mantém o próprio `CHANGELOG.md`. O protocolo
versiona o contrato à frente dos apps; consulte
[`talune-protocol/CHANGELOG.md`](talune-protocol/CHANGELOG.md).

Como testar playback: [talune-core/README.md](talune-core/README.md#como-testar-playback).

## Documentação

- [AGENTS.md](AGENTS.md): regras do workspace e dos subrepos.
- [docs/adr/0001-tauri-svelte-client-stack.md](docs/adr/0001-tauri-svelte-client-stack.md):
  stack do cliente 0.1.
- [docs/adr/0002-repository-topology-core-audio-client.md](docs/adr/0002-repository-topology-core-audio-client.md):
  topologia de repositórios e fronteira entre core, áudio e cliente.
- [docs/adr/0003-wire-and-artifact-versioning.md](docs/adr/0003-wire-and-artifact-versioning.md):
  linhas de versão da wire e do artefato.
- [docs/adr/0004-domain-dispatch-and-composition-root.md](docs/adr/0004-domain-dispatch-and-composition-root.md):
  despacho portátil no core e composition root no cliente.
- [labs/AGENTS.md](labs/AGENTS.md): acervo de bibliotecas, licenças e refs.
- [project-map.json](project-map.json): mapa de funções e camadas.
- [GOALS.md](GOALS.md): metas de estabilização do backend.
- `talune-core/docs/route.md`: estado real e próximo passo.
- `talune-protocol/docs/README.md`: contrato.
- `talune-design/docs/README.md`: design.

## Licença

Proprietária. Ver [LICENSE](LICENSE).
