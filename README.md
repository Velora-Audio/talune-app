# Velora Audio

> Repositório privado: https://github.com/Velora-Audio/velora-audio

Cliente TIDAL third-party com UI nativa por plataforma e núcleo Rust portátil.

## Repositórios

A raiz é um repo meta com `AGENTS.md`, `README.md`, `.agents` e
`skills-lock.json`. Os repos de produto ficam dentro dela e são ignorados pelo
Git da raiz.

| Repo | Papel |
| --- | --- |
| `talune-protocol` | contrato versionado, schema e fixtures |
| `talune-core` | auth, catálogo, biblioteca, fila e decoding |
| `talune-design` | tokens, UI/UX, tipografia e assets |
| `talune-windows` | engine WASAPI e app WinUI 3 |
| `talune-apple` | apps macOS e iOS |
| `talune-android` | apps Android e Android TV |
| `labs` | acervo de pesquisa: catálogo de libs/licenças e refs (ignorado pelo Git) |

Linux entra depois, com repo próprio quando houver a primeira fatia de áudio
(ALSA/PipeWire). Até lá, fica no roadmap sem pasta.

## Modelo

```
talune-protocol
      │
talune-core
      │
      ├── talune-windows   engine Rust + app WinUI 3 (windows-reactor)
      ├── talune-apple     SwiftUI + CoreAudio/AVPlayer
      └── talune-android   Compose + Media3
```

Cada app pina uma versão do core. Atualização é bump de tag, não sincronização
de branch.

## Começo

Abra esta pasta no Zed. Leia [AGENTS.md](AGENTS.md) e depois
`talune-core/docs/route.md`.

```powershell
cd talune-core
.\workspace\bootstrap.ps1
```

## Regras

- UI nativa em todas as plataformas.
- Rust no núcleo, no contrato e nos engines.
- Nenhum segredo em commit, log ou fixture.
- Nenhum bypass de DRM.
- Nenhum código GPL/AGPL no produto.
- Commits atômicos e Conventional Commits.

## Estado

Fase ativa: contrato, core, Windows e adapter Apple.

- `talune-core`: funcional; auth, catálogo, biblioteca, fila, decode e CLI.
- `talune-protocol`: contrato v1 com schema, fixtures e validação no CI.
- `talune-windows`: engine `taluned-win` com WASAPI, controller e named pipe em
  `engine/`; app WinUI 3 ainda não existe.
- `talune-apple`: `talune-apple-native` com CoreAudio compilando em macOS; sem
  app nem FFI.
- `talune-android`: só docs. Nenhum Gradle, nenhum código.
- Linux: roadmap, sem repo até a primeira fatia de áudio.

Android e Linux não estão em desenvolvimento. A Apple tem apenas o adapter de
áudio; os apps entram depois de FFI e pacote Swift.


## Versões

| Repo | Tag | Conteúdo |
| --- | --- | --- |
| `talune-protocol` | `v1.2.0` | contrato: envelope, eventos tipados, `auth.status`, `playback.denied` |
| `talune-core` | `v0.2.0` | auth PKCE, catálogo, playback v1, DASH, player compartilhado |
| `talune-windows` | `v0.2.0` | engine WASAPI sobre o player compartilhado |
| `talune-apple` | `v0.2.0` | saída CoreAudio validada em device |
| `talune-android` | `v0.1.0` | documentação apenas |

Como testar playback: [talune-core/README.md](talune-core/README.md#como-testar-playback).

## Documentação

- [AGENTS.md](AGENTS.md): regras do workspace e dos subrepos.
- [labs/AGENTS.md](labs/AGENTS.md): acervo de bibliotecas, licenças e refs.
- [project-map.json](project-map.json): mapa de funções e camadas.
- [GOALS.md](GOALS.md): metas de estabilização do backend.
- `talune-core/docs/route.md`: estado real e próximo passo.
- `talune-protocol/docs/README.md`: contrato.
- `talune-design/docs/README.md`: design.

## Licença

Proprietária. Ver [LICENSE](LICENSE).
