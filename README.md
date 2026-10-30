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
      ├── talune-windows   engine Rust + WinUI 3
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

Fase ativa: contrato, core e Windows.

- `talune-core`: código funcional, 22 testes.
- `talune-protocol`: v0.1, 8 testes.
- `talune-windows`: áudio validado pelo CLI; UI e engine no repo ainda pendentes.
- `talune-apple`: só docs. Nenhum código.
- `talune-android`: só docs. Nenhum Gradle, nenhum código.
- Linux: roadmap, sem repo até a primeira fatia de áudio.

Apple, Android e Linux não estão em desenvolvimento. Os repos existem para
fechar arquitetura, contrato e critérios de entrada.

## Documentação

- [AGENTS.md](AGENTS.md): regras do workspace e dos subrepos.
- [labs/AGENTS.md](labs/AGENTS.md): acervo de bibliotecas, licenças e refs.
- `talune-core/docs/route.md`: estado real e próximo passo.
- `talune-protocol/docs/README.md`: contrato.
- `talune-design/docs/README.md`: design.

## Licença

Proprietária. Ver [LICENSE](LICENSE).
