# Velora Audio

> Repositório privado: https://github.com/Velora-Audio/velora-audio

Cliente TIDAL third-party com UI Svelte 5 sobre Tauri 2 e núcleo Rust portátil.

## Repositórios

A raiz é um repo meta com `AGENTS.md`, `README.md`, `.agents` e
`skills-lock.json`. Os repos de produto ficam dentro dela e são ignorados pelo
Git da raiz.

| Repo | Papel |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | auth, catálogo, biblioteca, fila e decode |
| `talune-platform` (novo) | engine de plataforma: cliente do engine, supervisor, sidecar WASAPI, DPAPI e CoreAudio |
| `talune-design` | tokens, UI/UX, tipografia e assets |
| `talune-client` (novo) | cliente Svelte 5 + Tauri 2: UI, shell e empacotamento |
| `talune-windows` | arquivamento: engine WASAPI e app WinUI 3 antigo |
| `talune-apple` | arquivamento: CoreAudio e apps SwiftUI antigos |
| `talune-android` | arquivamento: docs de Media3 e app Compose antigo |
| `labs` | acervo de pesquisa: catálogo de libs/licenças e refs (ignorado pelo Git) |

Linux entra depois, com repo próprio quando houver a primeira fatia de áudio
(ALSA/PipeWire). Até lá, fica no roadmap sem pasta.

## Modelo

```
talune-protocol
      │
      ├── talune-core       domínio Rust portátil
      └── talune-platform   engine, sidecar e segredos

talune-core ─────┐
talune-platform ─┼── talune-client   Svelte 5 + Tauri 2
talune-design ───┘
```

Cada cliente pina uma versão do core e do protocolo. Atualização é bump de tag,
não sincronização de branch.

## Começo

Abra esta pasta no Zed. Leia [AGENTS.md](AGENTS.md) e depois
`talune-core/docs/route.md`.

```powershell
cd talune-core
.\workspace\bootstrap.ps1
```

## Regras

- UI em Svelte 5 sobre Tauri 2 em todos os alvos, com o WebView do sistema.
- Rust no núcleo, no contrato, na plataforma e no shell Tauri.
- Nenhum segredo em commit, log ou fixture.
- Nenhum bypass de DRM.
- Nenhum código GPL/AGPL no produto.
- Commits atômicos e Conventional Commits.

## Estado

Fase ativa: 0 — verdade e governança do programa 0.1. Os cinco alvos são Windows
11, macOS 13+, Android, iOS 16.4+ e Android TV.

- `talune-core`: funcional; auth, catálogo, biblioteca, fila, decode e CLI.
- `talune-protocol`: contrato 0.10.0/wire 1.12 com schema, fixtures e validação
  no CI.
- `talune-platform`: planejado; recebe o engine Windows, o CoreAudio e os docs
  Android em extração move-only.
- `talune-client`: planejado; Svelte 5 com Vite e shell Tauri 2.
- `talune-windows`: congelado; engine e app WinUI 3 servem de referência até a
  extração.
- `talune-apple`: congelado; CoreAudio serve de referência até a extração.
- `talune-android`: congelado; só docs.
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
- [labs/AGENTS.md](labs/AGENTS.md): acervo de bibliotecas, licenças e refs.
- [project-map.json](project-map.json): mapa de funções e camadas.
- [GOALS.md](GOALS.md): metas de estabilização do backend.
- `talune-core/docs/route.md`: estado real e próximo passo.
- `talune-protocol/docs/README.md`: contrato.
- `talune-design/docs/README.md`: design.

## Licença

Proprietária. Ver [LICENSE](LICENSE).
