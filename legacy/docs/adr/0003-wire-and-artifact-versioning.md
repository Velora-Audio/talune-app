# ADR 0003 — Duas linhas de versão: wire e artefato

Status: aceito em 2026-11-04.

Complementa o ADR 0001 e o ADR 0002, que continuam válidos. Vale para os cinco
repositórios ativos; `talune-windows`, `talune-apple` e `talune-android` estão
arquivados e ficam congelados como estão.

## Contexto

### Fatos verificados

O `talune-protocol` tem quatro contagens que não conversam: crate `0.10.0`
(`Cargo.toml:3`), wire `1.12` (`src/lib.rs:5-6`), último release `1.11.0`
(`CHANGELOG.md:29`) e tags `v0.1.0`, `v1.2.0` e `v1.3.0`. No commit de
`v1.3.0` o crate ainda era `0.1.0` (`git show v1.3.0:Cargo.toml`): a tag sempre
nomeou a wire. `docs/route.md:26` planejava `v1.4.0`, que não existe.

O `CHANGELOG.md` tem doze releases (`0.1.0`, `1.1.0`, `1.2.0` a `1.11.0`);
nove não têm tag: `1.1.0` e `1.4.0` a `1.11.0`. A contagem de oito esquece
`1.1.0`. A spec da próxima wire pede wire `1.13`, crate `0.11.0` e tag
`v1.13.0` (`docs/specs/2026-11-03-wire-v1.13-client-methods.md:3-6,709`); a tag
só é coerente se nomear a wire.

| Repo | Declarado hoje | Tags | CHANGELOG |
| --- | --- | --- | --- |
| `talune-core` | `0.1.0` (`Cargo.toml:13`), protocolo `0.10.0` (`:30`) | `v0.1.0`, `v0.2.0` | só `0.1.0` (`CHANGELOG.md:340`) |
| `talune-audio` | `0.1.0` (`Cargo.toml:7`) | nenhuma | nenhum |
| `talune-design` | `meta.version` 3 (`tokens/talune.tokens.json:4`) | `v0.1.0` | `0.1.0` (`CHANGELOG.md:71`) |
| `talune-windows`, `talune-apple` | `0.1.0` (`app/Cargo.toml:3`, `native/Cargo.toml:3`) | `v0.1.0`, `v0.2.0` | só `0.1.0` |
| `talune-android` | nenhum manifesto | `v0.1.0` | `0.1.0` (`CHANGELOG.md:15`) |
| `talune-client` | não existe no disco | nenhuma | nenhum |

`talune-core/docs/route.md:59` registra "v1.12 no protocolo; core consome
0.10.0" e trata a dupla como normal. A spec de alinhamento do core diz que
"sem uma regra escrita, a dependência por path esconde a versão exigida"
(`talune-core/docs/specs/2026-11-03-protocol-v1.12-alignment.md:8-11`).

## Decisão

1. Duas linhas, declaradas separadamente.

**Wire** — `MAJOR.MINOR`, só no `talune-protocol`. É o contrato que o engine e
o cliente falam. Fonte: `PROTOCOL_MAJOR`/`PROTOCOL_MINOR` (`src/lib.rs:5-6`); o
handshake carrega só `major` e `minor` e compara só o major
(`src/lib.rs:10-23`). Consumidores: `talune-engine-pipe`
(`crates/talune-engine-pipe/src/client.rs:286-300`), o engine Windows, os apps
(`talune-windows/app/src/session.rs:323`) e o futuro `talune-client`. O
`talune-audio` serve o pipe do engine, não fala a wire.

**Artefato** — `MAJOR.MINOR.PATCH`, em cada repo. É a API Rust que o core
consome e, por extensão, a versão de cada repositório. Fonte: o manifesto. O
core declara `talune-protocol = { version = "0.10.0" }` (`Cargo.toml:30`); o
`talune-apple/native` consome o protocolo por path (`native/Cargo.toml:10-11`);
o cliente consome o core por FFI.

As duas quebram por motivos diferentes: um tipo novo no crate pode não mudar a
wire; um refactor de Rust pode quebrar a API sem tocar nela.

2. O que sobe cada linha:

| Mudança | Wire | Artefato |
| --- | --- | --- |
| Campo opcional, método, evento, erro ou capability nova | MINOR | MINOR |
| Correção sem mudar forma, semântica ou API pública | não muda | PATCH |
| Documentação, teste, build, performance | não muda | PATCH |
| Remover ou renomear campo, método ou evento | MAJOR | MAJOR, ou MINOR em 0.x |
| Mudar tipo, tornar campo obrigatório, fechar enum | MAJOR | MAJOR, ou MINOR em 0.x |
| Mudar semântica de campo ou método existente | MAJOR | MAJOR, ou MINOR em 0.x |
| Envelope, framing ou handshake | MAJOR | MAJOR |

Campo público novo em struct que o consumidor constrói é quebra; só é MINOR com
`#[non_exhaustive]` ou construtor. O protocolo deve adotar um dos dois antes de
`1.0.0`.

3. A wire não tem PATCH: `ProtocolVersion` tem dois campos e o handshake aceita
qualquer minor do mesmo major (`src/lib.rs:21-23`). Correção sem mudança de
wire é PATCH do crate.

4. A wire pode chegar a 2.0, único caminho para remover campo, método ou
evento. Exige plano de migração e janela de suporte: o engine 2.x responde 1.x
e 2.x até o primeiro cliente 1.x sair. A 1.12 já é estável: a spec 1.13 é
aditiva, aceita 1.12↔1.13 nas duas direções e gateia campo novo por
`hello.protocol.minor >= 13` (`docs/specs/2026-11-03-wire-v1.13-client-methods.md:21-23,685-687`).

5. O crate fica em 0.x até o produto 0.1. Em 0.x, quebra sobe MINOR e é
marcada como quebra; aditivo sobe MINOR; correção sobe PATCH. Vai a 1.0.0 só
por decisão do dono, registrada no CHANGELOG, depois do 0.1 do produto e de
duas releases MINOR sem quebra; depois, quebra sobe MAJOR.

Em 2026-11-11 o dono declarou 1.0.0 do produto: `talune-protocol` crate 1.0.0
com wire 1.23 e tag `v1.23.0`; `talune-core`, `talune-audio` e `talune-client`
em 1.0.0 com tag `v1.0.0`. `talune-design` segue em `meta.version` 3.

6. Tag `vX.Y.Z`, uma por repo, nomeia a linha primária. No protocolo é a wire:
`v1.13.0` significa wire 1.13 e o terceiro número é sempre 0; o crate fica no
`Cargo.toml` e no CHANGELOG. Nos demais é o artefato.
A tag exige versão no manifesto (ou em `PROTOCOL_MAJOR`/`PROTOCOL_MINOR`),
`## [X.Y.Z]` no CHANGELOG com data e, no protocolo, a versão do crate, e commit
de release em `main` com CI verde. A partir de 2026-11-04, tag não existe sem
entrada e entrada de release não fica sem tag; as anteriores ficam como
história. Tag publicada não é movida, apagada nem recriada.

7. As nove releases sem tag não ganham tag retroativa. O CHANGELOG é a única
história até 2026-11-04; criar as tags agora afirmaria um release que não passou
pelo gate, e não há commit de release para todas: 1.4 a 1.6 têm
`chore(protocol): release`, 1.7 a 1.11 não. A disciplina começa no próximo bump:
wire 1.13, crate 0.11.0, tag `v1.13.0` (ou `v1.12.0`/`0.10.0`, se a 1.12 for
lançada antes). As tags antigas `v1.2.0`/`v1.3.0` e as `v0.2.0` sem entrada
ficam como história; não são reescritas nem precedente.

8. A ordem é `talune-protocol` → `talune-core` → `talune-audio` →
`talune-design` → `talune-client`. Áudio e design não consomem a wire; a ordem
é a da release do produto. Arquivados não recebem tag.

9. Quem pode bumpar:

| Ação | Agente | Dono |
| --- | --- | --- |
| Entrada em `[Unreleased]` | sim | sim |
| PATCH ou MINOR de artefato | sim, com justificativa | sim |
| MINOR de wire | só com spec aprovada pelo dono | sim |
| MAJOR de qualquer linha | não | sim |
| Declarar `1.0.0` | não | sim |
| Criar, mover ou apagar tag | não | sim |
| Editar entrada de release publicada | não | não |
| Tag retroativa | não | não |

O risco é específico: um agente escreve número com a mesma facilidade com que
escreve código. As nove releases sem tag são o sintoma. A §9 da raiz checa tag
contra CHANGELOG, manifesto e tabela. Divergência bloqueia a release.

10. Tabela de mapeamento. É o anexo vivo deste ADR e a fonte única da relação
wire ↔ artefato. A decisão é imutável; a tabela é atualizada no commit de cada
release.

| Repo | Artefato | Hoje | Wire | Última tag | CHANGELOG | Estado |
| --- | --- | --- | --- | --- | --- | --- |
| `talune-protocol` | crate | `1.0.0` | `1.23` | `v1.3.0` | `1.23.0` | 1.0.0 preparado; tag `v1.23.0` do dono pendente |
| `talune-core` | workspace | `1.0.0` | `1.23` via `1.0.0` | `v0.2.0` | `1.0.0` | 1.0.0 preparado; tag `v1.0.0` do dono pendente |
| `talune-audio` | workspace | `1.0.0` | não fala | nenhuma | `1.0.0` | 1.0.0 preparado; tag `v1.0.0` do dono pendente |
| `talune-design` | tokens | `meta.version` 3 | não fala | `v0.1.0` | `0.1.0` | sem versão de artefato |
| `talune-client` | app | `1.0.0` | `1.23` via `1.0.0` | nenhuma | `1.0.0` | 1.0.0 preparado; tag `v1.0.0` do dono pendente |

As tags `v1.23.0` (protocolo) e `v1.0.0` (core, áudio e cliente) só são criadas
pelo dono depois do CI verde na main; a coluna "Hoje" registra o estado
preparado, não uma tag já publicada.

A tabela não é duplicada em cada repo: a wire é um fato do protocolo, o crate é
um fato do manifesto e o mapeamento é o único dado que nenhum repo vê sozinho.
Cópia local divergiria; foi o que aconteceu entre `docs/route.md`,
`CHANGELOG.md` e as tags. A raiz enxerga os cinco repos (AGENTS.md §1).

## Consequências

- Os quatro números passam a ter dono e leitura única; a tag volta a ser
  reproduzível, a auditoria é mecânica e nenhum release é inventado.
- A tag do protocolo nomeia a wire, não o crate; `v1.13.0` convive com crate
  `0.11.0` e obriga a consultar a tabela. A semântica varia por repo, exceção
  declarada; a entrada do CHANGELOG nomeia as duas versões.
- O `talune-design` não tem versão de artefato; a tag é a única declaração. A
  história do protocolo fica com nove releases sem tag, lacuna visível e
  assumida, e cada release ganha um passo manual: entrada, bump, tabela e tag.

## Alternativas rejeitadas

- **Wire como única versão, crate seguindo.** Um refactor de Rust sem mudança
  de wire forçaria bump de wire; uma mudança de engine sem tipo forçaria bump
  de crate; e o crate reivindicaria `1.13` estável quando ainda é `0.x`. O core
  consome `0.10.0` enquanto o cliente negocia `1.12`: superfícies diferentes.
- **Tag do protocolo igual ao crate (`v0.11.0`).** Colocaria `0.11.0` depois de
  `1.11.0` numa história indexada pela wire e obrigaria a reescrever as
  entradas ou aceitar versão não monotônica. O crate é `publish = false`.
- **Tag retroativa** e **PATCH de wire**: ver decisões 7 e 3.

## Gatilho de reversão

- Se um release do protocolo precisar de patch de crate que um cliente fixe e a
  tag de wire não expressar, a saída é uma tag secundária `crate-vX.Y.Z` por
  ADR novo; não é renomear a tag de wire.
- Se o produto virar um repo único com uma tag só, as linhas voltam a uma; se a
  tabela ficar dois releases sem atualização, ela vira arquivo gerado por CI.
  Os dois casos exigem ADR novo.

## ADRs anteriores

| ADR | Efeito |
| --- | --- |
| 0001 — Cliente Svelte 5 com Tauri 2 (`docs/adr/0001-tauri-svelte-client-stack.md`) | continua válido; a menção "0.10.0/wire 1.12" é o exemplo das duas linhas |
| 0002 — Topologia de repositórios (`docs/adr/0002-repository-topology-core-audio-client.md`) | continua válido; define os cinco repos que esta regra versiona |

## Pendências

- Aplicar no primeiro release depois do merge de
  `fix/TAURI-SVELTE-transport-graves` no core: tag no protocolo, depois core,
  áudio, design e cliente. Este ADR não cria tag.
- Corrigir `talune-protocol/docs/versioning.md:5-9` (a wire não tem PATCH) e
  `docs/route.md:26` (`v1.4.0` nunca foi publicada), citando este ADR.
- Reconciliar as tags sem entrada: core, windows e apple têm `v0.2.0` com
  CHANGELOG só até `0.1.0`. É nota histórica no CHANGELOG de cada repo, não
  entrada de release inventada.
- Dar ao `talune-design` um campo de versão de artefato, ou declarar que a tag
  é a única versão.
- Criar o `talune-client` em `0.1.0`, com a primeira tag só no primeiro release.
