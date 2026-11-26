# ADR 0006 — Monorepo do produto: um repositório, uma tag, um pipeline

Status: proposto em 2026-11-26.

## Contexto

O ADR 0002 assumiu a topologia D (cinco repos ativos) registrando como risco
aceito: bumps cruzados, cinco CI/tag/changelog para um dono só e commits não
atômicos entre repos. Três semanas depois, os riscos se materializaram:

- `talune-core` e `talune-client` só compilam com os irmãos clonados ao lado,
  por dependências `path` que atravessam repos.
- O CI dos repos emula um monorepo: resolve branch por nome com
  `git ls-remote`, faz múltiplos checkouts com um PAT (`TALUNE_REPOS_TOKEN`) e
  monta o release a partir das `main` dos irmãos, sem pin de tag.
- A regra R5 do ADR 0005 faz quase toda feature cruzar protocol, core e client;
  uma mudança semântica única virou uma sequência de commits em três repos,
  cada um com branch, squash e gate próprios.
- O ADR 0003 já previu este momento: "se o produto virar um repo único com uma
  tag só, as linhas voltam a uma".
- O produto confirmou ter um cliente único nos cinco alvos; não existe segundo
  consumidor do core e a topologia D não criou o segundo.

## Decisão

1. `talune-protocol`, `talune-core`, `talune-audio`, `talune-client` e
   `talune-design` fundem-se num repositório único, com a meta-raiz
   `velora-audio` como base. O histórico é preservado com `git filter-repo`
   (`--to-subdirectory-filter`), com prefixo de tag por repo para evitar a
   colisão dos `v1.1.0` atuais.
2. `talune-app` fica fora da fusão: é o canal público de releases e do updater
   (`latest.json`, Casks) e o endpoint do `tauri-plugin-updater`.
3. Uma versão de produto, um `CHANGELOG.md` e uma tag `vX.Y.Z` por release. A
   wire `MAJOR.MINOR` continua existindo como constante de handshake
   (`PROTOCOL_MAJOR`/`PROTOCOL_MINOR`) entre shell e engine, sem tag própria.
   Aplica o gatilho de reversão do ADR 0003.
4. Toolchain Windows único: MSVC, executando o que os ADRs 0001 e 0001a já
   exigem ("MSVC antes da primeira UI"). O GNU sai; o spike S1 confirma na
   prática antes do primeiro release do monorepo.
5. Linux mantém o ADR 0016 do core: engine fora do processo, IPC por Unix
   socket, com segredo fora do processo da UI.
6. O fluxo vira trunk-based: `main` e branches curtas; `develop`, `staging` e
   `release/*` acabam. O CI volta a rodar em PR (job Linux) e em push na
   `main`.
7. A fronteira de camada deixa de ser o repo e passa a ser o workspace:
   `cargo-deny` (bans de arestas entre crates e de licenças) e um teste que
   trava o 1:1 entre `commands.rs` do shell e os `methods::*` do protocolo (R5).
8. Branches de longa duração, tabelas de tag por repo e CHANGELOGs múltiplos são
   aposentados no mesmo commit da fusão.

## Consequências

- Mudança de contrato, core, áudio e UI passa a ser um PR único, atômico,
  revisável e testável junto.
- O CI deixa de usar `TALUNE_REPOS_TOKEN` para montar checkouts; resta o token
  de publicação no `talune-app`.
- `project-map.json` é reescrito com os paths do monorepo no mesmo commit da
  fusão (regra da raiz).
- A unificação de features do Cargo exige build de release por pacote (`-p`),
  nunca `--workspace`, para continuar enxergando feature faltante como
  consumidor real (o caso `tokio/macros` não pode se repetir).
- Os cinco repos antigos são arquivados como somente-leitura, não apagados:
  specs e CHANGELOGs antigos apontam para eles.

## Riscos

- A fusão reescreve endereços de arquivo no histórico (prefixo por repo); o
  blame sobrevive por `git log --follow`, mas links de diffs antigos quebram.
  Mitigado: os repos antigos continuam somente-leitura no GitHub.
- Um lockfile unificado muda a resolução de versões das dev-dependencies. A
  comparação do lock novo contra os quatro antigos é critério de aceite da
  fase de workspace.
- Docs internos divergem entre si (`route.md` vs `status.md` vs
  `system.md`); a sanitização é fase obrigatória da fusão, com
  `PROTOCOL_MAJOR/MINOR` como única fonte da wire.

## Alternativas rejeitadas

- Manter os cinco repos pinados por tag: corrige a reprodutibilidade, mas cobra
  o preço máximo de processo para um dono único e não cria atomicidade.
- Monorepo sem o áudio: fronteira limpa no papel, mas as portas do áudio
  (`Output`, `DomainHandler`, cofre) evoluem junto com o composition root e a
  independência não tem consumidor.
- Monorepo Rust com cliente separado por tag: só se paga com um segundo
  consumidor do core, que não existe.

## ADRs anteriores

| ADR | Efeito |
| --- | --- |
| 0001 — Cliente Svelte 5 + Tauri 2 | mantém; MSVC confirmado |
| 0001a — Comparativo de stacks | mantém |
| 0002 — Topologia multi-repo | revogado por este ADR |
| 0003 — Wire vs artefato | gatilho de reversão aplicado: uma linha, uma tag |
| 0004 — Dispatch portátil + root | mantém |
| 0005 — Regra dura de camada R1–R8 | mantém íntegro; enforcement muda de repo para workspace |
| Core 0005 — Multi-repo | revogado |
| Core 0016 — Contrato único, transporte por plataforma | mantém, com a emenda do ADR 0004 (mobile in-process, sem UniFFI) |

## Gatilho de reversão

- Se a unificação de features do Cargo esconder quebra de build de consumidor
  de forma recorrente mesmo com build por pacote, o workspace pode ser
  particionado em `default-members` sem quebrar o repo único.
- `talune-app` nunca entra no monorepo enquanto for o canal público do updater.
