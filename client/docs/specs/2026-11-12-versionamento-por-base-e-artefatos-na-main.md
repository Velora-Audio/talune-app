# Spec: Versionamento por base e artefatos na main

- Data: 2026-11-12
- Revisão: 2026-11-12 (respostas do dono incorporadas)
- Status: proposta
- Autor: agente Zed, a pedido do dono
- Repo: `talune-client`
- Skill: `spec-driven-development` (fases Specify; sem Plan/Tasks/Implement neste turno)

## 1. Contexto

O dono pede: um único parâmetro de versão base (ex.: `1.0.0`); cada commit na
`main` deriva uma versão efetiva dessa base; mudar a base (`1.0.0` → `2.0.0`)
propaga para manifests e artefatos; DMG, MSIX e cask Homebrew saem de commits
da `main`; todo push na `main` roda o CI com versionamento; nenhuma outra
branch roda pipeline; tags continuam do dono e nomeiam base/wire, não commits.

Respostas do dono (2026-11-12, incorporadas nesta revisão):

1. Todo push na `main` gera action; aceita rotina semanal que só builda se a
   última build tiver mais de 7 dias. Não entendeu a diferença entre "CI em
   todo push" e "artefato em todo push" — a spec agora explica.
2. `version.json` confirmado como fonte.
3. Queria MSIX, mas fica no MSI se MSIX for muito trabalho de manter.
4. Homebrew: tanto faz, desde que instale via CLI.
5. Amador; quer Microsoft Store de graça ou Winget.
6. Acha tag melhor para irmãos; pediu análise tag vs `main`.
7. Conteúdo do `version.json` delegado ao agente.

Estado verificado hoje:

- Duas linhas de versão na raiz: wire `MAJOR.MINOR` só no protocolo e artefato
  `MAJOR.MINOR.PATCH` em cada repo (`../AGENTS.md:168`).
- 1.0.0 declarado pelo dono em 2026-11-11: protocolo crate `1.0.0` com wire
  `1.23` e tag `v1.23.0`; core, áudio e cliente em `1.0.0` com tag `v1.0.0`
  (`../AGENTS.md:176-177`; tabela do ADR em
  `../docs/adr/0003-wire-and-artifact-versioning.md:137-143`).
- Protocolo: crate `1.0.0` (`talune-protocol/Cargo.toml:3`), wire `1.23`
  (`talune-protocol/src/lib.rs:5-6`).
- Core: workspace `1.0.0` (`talune-core/Cargo.toml:13`), consome protocolo por
  path com `version = "1.0.0"` (`talune-core/Cargo.toml:31`).
- Áudio: workspace `1.0.0` (`talune-audio/Cargo.toml:7`).
- Cliente: `1.0.0` em `package.json:3`, `src-tauri/tauri.conf.json:4`,
  `src-tauri/Cargo.toml:3` e `engine/Cargo.toml:3`.
- CI roda só em `push` na `main` (`talune-client/.github/workflows/ci.yml:3-5`);
  jobs `frontend`, `rust` e `engine` sem nenhum passo de bundle ou upload
  (verificado por leitura integral do `ci.yml`).
- Release macOS só por `workflow_dispatch` na `main`
  (`talune-client/.github/workflows/release-macos.yml:4-26`), com trava
  `release só na main` (`release-macos.yml:72-77`) e upload só do DMG como
  artifact (`release-macos.yml:102-106`); anexar ao release é manual
  (`talune-client/docs/distribuicao-macos.md:89-95`).
- Irmãos entram por checkout com `TALUNE_REPOS_TOKEN`, `ref: main` no `ci.yml`
  (`talune-client/.github/workflows/ci.yml:47-67`) e por inputs
  `protocol_ref`/`core_ref`/`audio_ref` com default `main` no release macOS
  (`release-macos.yml:15-39`).
- Distribuição atual: nenhum build roda automaticamente; release macOS é
  dispatch; Windows, MSIX e Flatpak são locais/manuais
  (`talune-client/docs/distribuicao.md:14-15`).
- Windows gera MSI/NSIS via `npx tauri build --bundles msi,nsis`
  (`talune-client/scripts/build-windows.ps1:34`); `CARGO_TARGET_DIR` contorna o
  espaço no caminho (`build-windows.ps1:14-17`). Na Store, o NSIS instala com
  `/S` e o MSI com `/quiet` (`talune-client/docs/distribuicao.md:100-110`).
- MSIX é externo ao Tauri: `MakeAppx.exe` + `signtool.exe` do Windows SDK
  (`talune-client/scripts/build-msix.ps1:43-66`); versão lida do
  `tauri.conf.json` e convertida para 4 partes `"$version.0"`
  (`build-msix.ps1:117-123`); manifesto troca `__PUBLISHER__`, `__VERSION__`,
  `__EXECUTABLE__`, `__ARCH__` (`build-msix.ps1:125-130`); saída
  `dist\msix\Talune_${version}_x64.msix` (`build-msix.ps1:132-134`); sem
  certificado, sai sem assinatura e só instala em developer mode
  (`build-msix.ps1:164-166`).
- Cask modelo com `version "1.0.0"`, `sha256 :no_check` e URL de release
  privado (`talune-client/packaging/homebrew/talune.rb:2-5`); `build-mac.sh`
  lê a versão do `tauri.conf.json` (`talune-client/scripts/build-mac.sh:112`),
  calcula o SHA (`build-mac.sh:111`), usa `TALUNE_DMG_URL` ou `file://`
  (`build-mac.sh:120-124`) e grava `dist/homebrew/talune.rb`.
- macOS só compila no macOS (`build-mac.sh:55`); DMG/APP localizados por `find`
  com falha dura se ausentes (`build-mac.sh:104-109`); em repo privado o asset
  exige login e o brew não baixa sem URL pública
  (`talune-client/docs/distribuicao-macos.md:102-105`).
- Tag exige manifesto (ou `PROTOCOL_MAJOR`/`PROTOCOL_MINOR`) +
  `## [X.Y.Z]` no CHANGELOG + commit de release em `main` com CI verde
  (`../docs/adr/0003-wire-and-artifact-versioning.md:95-98`); só o dono cria
  tag, sobe MAJOR ou declara `1.0.0` (`../AGENTS.md:174`); fluxo
  feature → develop → staging → main (`../AGENTS.md:182`); tag publicada não é
  reescrita (`../AGENTS.md:184`); um commit por repo, não um commit para a raiz
  (`../AGENTS.md:164`).
- Skill operacional: wire `MAJOR.MINOR` com tag `vMAJOR.MINOR.0`, artefato
  `MAJOR.MINOR.PATCH` com tag `vMAJOR.MINOR.PATCH`
  (`../.agents/skills/talune-release-and-versioning/SKILL.md:29`); tag só com
  entrada no CHANGELOG (`SKILL.md:37`); só o dono cria/move/apaga tag
  (`SKILL.md:39`); pipeline só em `push` na `main` (`SKILL.md:53`); release
  macOS só por dispatch, tag não dispara build (`SKILL.md:79-84`).

Fatos GitHub usados nesta revisão (fornecidos na tarefa; não verificados
localmente): runners Linux 2-core $0,006/min, Windows 2-core $0,010/min, macOS
$0,062/min; Free inclui $12/mês de compute; macOS custa ~10x Linux; build macOS
de 10–15 min custa ~$0,62–0,93 e Windows ~$0,10; `schedule` só roda na default
branch, exige o workflow nela, mínimo 5 min, UTC, e em repo público desativa
após 60 dias sem atividade; default branch hoje é `develop`; Winget exige URL
pública (`Error-Installer-Availability`); tap Homebrew é repo público com DMG em
URL pública; registro individual na Store é gratuito desde set/2025 e a Store
aceita MSI/NSIS Win32.

## 2. Objetivo

Dar ao dono um versionamento previsível e barato onde:

1. A base (`1.0.0`, depois `2.0.0`) é declarada em `version.json`, versionado e
   auditável.
2. Cada commit na `main` do cliente gera uma versão efetiva derivada da base,
   usada nos nomes de MSI/NSIS, DMG e cask (MSIX só como opt-in), sem criar tag
   por commit.
3. Todo push na `main` roda o CI barato (versão + testes); nenhuma outra branch
   roda pipeline. Artefatos pesados são gated.
4. MSI/NSIS são o primário Windows; MSIX é opt-in. Homebrew sai via tap público
   com instalação por CLI. Winget primeiro, Store depois.
5. Tags continuam do dono, nomeiam base/wire e exigem CHANGELOG + CI verde.

## 3. Não-objetivos

- Não muda a wire (`1.23`) nem cria wire por commit; wire continua
  `MAJOR.MINOR` só no protocolo.
- Não cria tag por commit, não move tag publicada, não reescreve história.
- Esta spec não cria o repo do tap, não abre conta na Store, não submete PR ao
  `winget-pkgs` e não compra certificado; isso está checklistado na spec irmã
  de distribuição.
- Não leva Android, iOS, Android TV ou Flatpak para o CI; desktop apenas
  (Windows e macOS). Mobile não tem build no repo; Flatpak segue inviável
  porque o engine Linux devolve `engine_unavailable`
  (`talune-client/docs/distribuicao.md:112-122`).
- Não propõe implementação completa de código ou YAML pronto; esta spec é o
  contrato de design.

## 4. Premissas

1. Repos continuam independentes com um commit por repo (`../AGENTS.md:164`).
2. O cliente consome protocolo/core/áudio por path; o CI faz checkout dos
   irmãos (hoje `ref: main`).
3. `cargo`/`npm`/`tauri` exigem SemVer de 3 partes; MSIX exige 4 partes.
   Comportamento exato do Tauri com metadado `+build` no nome do bundle: não
   verificado nesta máquina.
4. Preços e regras do GitHub acima são os fornecidos na tarefa; durações reais
   das builds (10–15 min macOS) são ordem de grandeza até medição nos primeiros
   runs: não verificado localmente.
5. Publisher e certificado de produção: não verificados; o script usa default
   `CN=Talune` (`build-msix.ps1:4`) e o manifesto usa placeholders
   (`packaging/msix/AppxManifest.xml:8-12`).
6. Default branch dos repos de código hoje é `develop`: não verificado
   localmente (informado via `gh repo view` na tarefa). O `schedule` semanal só
   funciona na default branch.

## 5. Decisão proposta

- D1. Fonte de verdade da base: arquivo versionado `version.json` no
  `talune-client` (confirmado pelo dono). Conteúdo mínimo proposto:
  `{"base": "1.0.0"}` e nada mais. `Publisher`, nome do tap, URLs e flags de
  build ficam fora do `version.json`: `Publisher` continua no modelo
  `packaging/msix/AppxManifest.xml` + parâmetro dos scripts, e tap/URLs vivem
  em variáveis do workflow (`TALUNE_TAP_REPO`, `TALUNE_DMG_URL`, esta última já
  lida em `build-mac.sh:120-124`). Motivo: `version.json` versiona o produto;
  infra vai em config de CI, que muda sem mudar a versão. Variável de Actions
  (`TALUNE_VERSION_BASE`) existe só como override em `workflow_dispatch` e
  perde para o arquivo quando ausente. Arquivo na raiz do workspace foi
  descartado: a raiz versiona só meta e ignora os repos de produto.
- D2. A base do cliente não bumpa irmãos automaticamente. Cada repo mantém sua
  base (protocolo wire+crate, core workspace, áudio workspace). Mudar a base do
  produto `1.0.0` → `2.0.0` significa um commit de release por repo, na ordem
  protocolo → core → áudio → cliente, cada um com sua tag do dono. O CI do
  cliente nunca escreve em manifests irmãos.
- D3. Versão efetiva por commit: `BASE_MAJOR.BASE_MINOR.(BASE_PATCH +
  distância)`, onde `distância = git rev-list --count <base-commit>..HEAD` no
  `talune-client` e `<base-commit>` é o commit mais recente alcançável de HEAD
  que mudou `version.json`. No próprio commit de base, `distância = 0` e a
  efetiva iguala a base. Ex.: base `1.0.0`, 3 commits após o commit que fixou
  `1.0.0` → `1.0.3`. SHA curto e `GITHUB_RUN_NUMBER` vão para metadados
  (`build-metadata.json`, Release notes, nome do artifact), nunca para o número
  da versão. Determinístico dado o histórico; reproduzível localmente com o
  mesmo clone. A tag `v<base>` continua sendo a promessa pública do dono,
  criada depois do CI verde, e não é pré-requisito do cálculo.
- D4. Manifestos commitados ficam na base (`1.0.0`). A efetiva é aplicada só
  no job de build, por overlay de config (ex.: `--config` do Tauri e
  `TALUNE_VERSION_EFETIVA` nos scripts), sem commit de volta. Isso evita loop
  de CI e tag por commit.
- D5. "CI em todo push" ≠ "artefato em todo push". CI em todo push = jobs
  baratos que sempre rodam: `resolve-version` + `frontend` + `rust` + `engine`
  (runners Linux/Windows, centavos por execução). Artefato em todo push =
  empacotar MSI/NSIS + DMG (+ MSIX opt-in) a cada push, o que liga o runner
  macOS de $0,062/min. Recomendação: CI sempre; artefatos sob gate D6. Se o dono
  pedir artefato em todo push, o custo está quantificado na seção 8: os $12
  mensais acabam em ~12–17 pushes com artefatos.
- D6. Gate de artefatos (recomendado `base-ou-trailer-ou-semanal`): os jobs
  `package-*` rodam se qualquer condição for verdadeira: (a) `version.json`
  mudou no push; (b) trailer `Release-Artifacts: dmg+msix` (ou `dmg`, `msix`,
  `msi`) no corpo do commit de merge; (c) cron semanal dispara e a última build
  de artefatos tem mais de 7 dias (ver D12); (d) `workflow_dispatch` manual.
  Todo push continua rodando versão + testes; só o empacotamento é gated.
- D7. Tags e CHANGELOG inalterados na essência: tag nomeia a base
  (`v1.0.0`, `v2.0.0`); protocolo nomeia a wire (`v1.23.0` com terceiro número
  sempre `0`). A tag é criada pelo dono depois do CI verde e não é
  pré-requisito do CI: `resolve-version` usa o commit de base, nunca a tag.
  Commits intermediários não tocam CHANGELOG; CHANGELOG recebe
  `## [Unreleased]` contínuo e promoção para `## [X.Y.Z] - AAAA-MM-DD` só no
  commit de base. Notas por commit vão para Release notes geradas do `git log`,
  não para o CHANGELOG.
- D8. Homebrew (resposta 4: CLI é o requisito). Recomendado: tap público
  `homebrew-talune` como caminho primário de CLI no macOS; cask local gerado
  pelo `build-mac.sh` como fallback de desenvolvimento. O CI gera o cask final
  com `version "<efetiva>"`, `sha256 "<real>"` e URL pública do DMG; o modelo
  com `:no_check` (`talune.rb:2-5`) sai do caminho de release. DMG em repo
  privado não serve para brew sem login; a URL pública vem do blocker resolvido
  na spec irmã (repo público de assets).
- D9. MSI/NSIS vs MSIX (resposta 3). Recomendado: MSI/NSIS como primário e
  único caminho mantido; MSIX vira job opt-in separado, fora do gate padrão, e
  só existe se o dono pedir o formato. Justificativa: Tauri gera MSI/NSIS
  nativamente (`build-windows.ps1:34`); a Store aceita MSI/NSIS Win32 sem exigir
  MSIX; o Winget aceita `msi` e `nullsoft` como `InstallerType`; MSIX exige
  Windows SDK + certificado e um script próprio (`build-msix.ps1:43-66`). Manter
  os dois formatos dobra a superfície de assinatura, Publisher e debug de
  layout sem ganho de distribuição para um produto amador. Se o MSIX ficar: 4
  partes `efetiva.distância`, `Publisher` versionado em config (nunca segredo),
  certificado em secrets, artifact `unsigned` quando sem cert.
- D10. Irmãos: tag vs `main` (resposta 6). Recomendado duplo: CI rápido segue em
  `main` (feedback imediato, acompanha o fluxo feature → develop → staging →
  `main`); build de artefato/release pinna por tag
  (`v1.23.0` no protocolo, `v1.0.0` em core e áudio). Custo da tag: release
  coordenada nos quatro repos, na ordem protocolo → core → áudio → cliente, com
  4 tags do dono. Benefício: build reproduzível e `build-metadata.json` capaz de
  dizer exatamente o que foi empacotado. O CI grava os pins usados; divergência
  de wire falha antes de compilar. `main` puro em artefato é descartado como
  padrão porque o SHA irmão não fica registrado e duas builds da mesma efetiva
  podem embutir cores diferentes.
- D11. Migração e compatibilidade em seção própria; nenhuma quebra na `main`
  atual: primeiro commit só adiciona `version.json` com `1.0.0` + job
  `resolve-version` em modo observação; empacotamento gated entra depois. A
  origem da distância é o commit de base, nunca a tag.
- D12. Cron semanal (resposta 1). Definição: workflow com `on.schedule` (ex.
  semanal, UTC) que só builda se a última build de artefatos na `main` tiver
  mais de 7 dias. Nuance do GitHub: `schedule` só roda na default branch e só
  se o arquivo existir nela; como a default hoje é `develop`, o arquivo do cron
  mora na `develop` e faz checkout da `main` para resolver versão e buildar, ou
  o dono muda a default para `main` (não recomendado: quebra o fluxo
  feature → develop → staging → main). O cron consulta a API de Actions
  (`actions: read`) pelo último run com sucesso do workflow de artefatos na
  `main`, compara idade e SHA/base; sem novidade (idade ≤ 7 dias ou mesmo SHA
  já buildado), sai sem buildar. O cron não faz push, então não há loop de CI;
  artifacts sobem como artifacts/release rascunho conforme a spec irmã.

## 6. Formato de versão por consumidor

| Consumidor | Fonte hoje | Formato efetivo | Exemplo (base `1.0.0`, distância 3, sha `abc1234`) | Observação |
| --- | --- | --- | --- | --- |
| Crate Rust (`src-tauri`, `engine`, core, áudio, protocolo crate) | `1.0.0` nos manifests | `MAJOR.MINOR.PATCH`, sem 4 partes, sem `+build` | `1.0.3` | Cargo não aceita 4 partes; efetiva aplicada em memória no CI |
| `package.json` / `tauri.conf.json` / nome MSI/NSIS/DMG | `1.0.0` | `MAJOR.MINOR.PATCH` | `Talune_1.0.3_x64-setup.exe`, `Talune_1.0.3_universal.dmg` | Nome do DMG hoje embute versão (`distribuicao.md:28-33`); manter padrão |
| MSIX opt-in (`AppxManifest.xml` + nome do `.msix`) | `"$version.0"` (`build-msix.ps1:117-123`) | `MAJOR.MINOR.PATCH.BUILD`, `BUILD` = distância | `1.0.3.3`, `Talune_1.0.3.3_x64.msix` | 4 partes obrigatórias; fora do gate padrão; `Publisher`/`ARCH` continuam placeholders trocados pelo script |
| Cask Homebrew (`version`, `url`, asset) | `version "1.0.0"` + `:no_check` (`talune.rb:2-5`) | `version "<efetiva>"`, `sha256 "<real>"`, URL pública com efetiva | `version "1.0.3"`, `Talune_1.0.3_universal.dmg` | Modelo com `:no_check` só para fallback local; release usa SHA real como já faz o `build-mac.sh` |
| Winget manifest | não existe | `PackageVersion: <efetiva>`, `InstallerUrl` pública, `InstallerSha256` | `Talune-1.0.3-x64.msi` via URL pública | `InstallerType: msi` ou `nullsoft`; detalhes na spec irmã |
| Wire do protocolo | `1.23` (`lib.rs:5-6`) | `MAJOR.MINOR`, sem PATCH, sem derivação por commit | `1.23` | Wire não muda por commit; bump só por spec aprovada e tag do dono |
| Tag do cliente/core/áudio | `v1.0.0` pendente | `vMAJOR.MINOR.PATCH` da base | `v1.0.0`, depois `v2.0.0` | Só o dono cria, após CI verde |
| Tag do protocolo | `v1.23.0` pendente | `vMAJOR.MINOR.0` da wire | `v1.23.0` | Terceiro número sempre `0` |

## 7. Derivação da versão por commit

Algoritmo canônico no job `resolve-version`:

1. Ler `base` de `version.json` (ou do override de dispatch, registrado como
   `base_override: true` nos metadados).
2. Localizar `<base-commit>`: o commit mais recente alcançável de HEAD que mudou
   `version.json`. Se ausente ou inválido, falhar conforme seção 9; a tag
   `v<base>` não é consultada aqui.
3. Calcular `distância = git rev-list --count <base-commit>..HEAD` com fetch
   completo do histórico (`fetch-depth: 0`); no próprio commit de base, `0`.
   Clone raso que não contém o commit de base falha em vez de chutar.
4. `efetiva = baseMajor.baseMinor.(basePatch + distância)`.
5. MSIX opt-in = `efetiva.distância`.
6. Publicar `base`, `base_commit`, `efetiva`, `msix`, `distância`, `sha`,
   `refs irmãs` (com pins quando houver) e `wire lida do checkout do protocolo`.

Mudança de base `1.0.0` → `2.0.0`: o commit que muda `version.json` para
`2.0.0` vira o novo `<base-commit>`; nesse commit `distância = 0` e a efetiva
é `2.0.0`. Cada commit seguinte soma 1 (`2.0.1`, `2.0.2`, ...). A tag `v2.0.0`
do dono continua sendo criada depois do CI verde e não zera nada por si só;
quem zera a contagem é o commit de base.

Propriedades:

- Determinístico dado o mesmo histórico e a mesma base; reproduzível com
  `git rev-list --count` local.
- Não monotônico sob rebase/squash que reescreva a `main` (distância pode
  encolher); por isso o SHA acompanha cada artifact e a tag continua sendo a
  única promessa pública.
- `GITHUB_RUN_NUMBER` foi descartado como primário: monotônico no workflow,
  mas não reproduzível localmente e acoplado ao histórico de execuções, não ao
  Git. `short SHA` foi descartado como número: não ordena e quebra SemVer de
  bundle.

## 8. Fluxo de CI na main

Todo `push` na `main` dispara; nenhuma outra branch dispara (política
main-only, mantida). O ponto que o dono não havia distinguido:

- "CI em todo push" = `resolve-version` + `frontend` + `rust` + `engine`.
  Barato, sempre verde-ou-vermelho, sem macOS dedicado além do que já existe.
- "Artefato em todo push" = somar `package-windows` + `package-macos` a cada
  push. Caro por causa do macOS.

Tabela de custo (preços fornecidos na tarefa; durações de build são ordem de
grandeza, não verificadas localmente):

| Carga | Runner | Duração típica | Custo por execução |
| --- | --- | --- | --- |
| CI barato (`frontend` + `rust` em Linux, `engine` em Windows) | Linux $0,006/min, Windows $0,010/min | minutos de um dígito | centavos |
| `package-windows` (MSI/NSIS) | Windows $0,010/min | ~10 min | ~$0,10 |
| `package-macos` (DMG + cask) | macOS $0,062/min | 10–15 min | ~$0,62–0,93 |
| Todo push com artefatos | Windows + macOS | — | ~$0,72–1,03 por push; os $12 mensais do Free acabam em ~12–17 pushes |

Recomendação: CI sempre; artefatos sob gate D6 (base mudou, trailer, cron
semanal >7 dias, ou dispatch). O CI loga em todo push
`artefatos: pulados (gate)` vs `artefatos: ativos (base-mudou|trailer|semanal|dispatch)`.

Tabela de jobs:

| Job | Quando roda | Entrada | Saída |
| --- | --- | --- | --- |
| `resolve-version` | sempre | `version.json`, histórico, refs irmãs | `base`, `base_commit`, `efetiva`, `msix`, `sha`, `build-metadata.json` |
| `frontend` / `rust` / `engine` | sempre | código + `base` para selo de versão em log | verde obrigatório |
| `package-windows` (MSI/NSIS; MSIX só opt-in) | só sob gate D6 | `efetiva`, secrets de assinatura quando houver | artifacts `Talune_<efetiva>_*.msi/.exe` (+ `.msix` opt-in) + `build-metadata.json` |
| `package-macos` (DMG + cask) | só sob gate D6 | `efetiva`, URL pública de destino | artifacts `Talune_<efetiva>_*.dmg` + `talune.rb` com SHA real |
| `publish-cask` / `publish-winget` | só em mudança de base ou dispatch, após decisão do dono | cask/manifest com SHA | PR/commit no tap e no `winget-pkgs` (detalhes na spec irmã) |
| `cron-semanal` | `schedule` semanal na default branch | API de Actions (`actions: read`) | dispara `package-*` só se último sucesso >7 dias e há novidade |

Passagem de versão entre jobs por `needs.resolve-version.outputs.*` e pelo
artifact `build-metadata.json`; nenhum job commita versão efetiva de volta no
repo. O cask de release e as Release notes são gerados, não editados à mão.

Texto do fluxo:

```text
push na main
  -> resolve-version (barato, sempre; falha cedo em version.json ausente/inválido,
     commit-de-base ausente ou wire-divergente)
  -> frontend + rust + engine (gate atual, sempre)
  -> gate D6? base-mudou OU trailer OU semanal(>7d) OU dispatch
       sim -> package-windows + package-macos -> artifacts + cask gerado
       não -> pula empacotamento, CI continua verde
  -> tag? nunca pelo CI; só o dono, após verde, nomeando a base
```

Cron semanal (sem loop): o run agendado lê os runs anteriores via API,
decide buildar ou sair; quando builda, publica artifacts sem fazer push na
`main`, então não re-dispara o `on.push`. Permissões mínimas: `contents: read`
para checkout + `actions: read` para a consulta de idade. Arquivo do cron mora
na default branch (`develop` hoje); se o dono mudar a default para `main`, o
arquivo muda junto — ver seção 10 e spec irmã.

## 9. Casos de erro e o que falha

| Caso | Sintoma | O CI faz |
| --- | --- | --- |
| `version.json` ausente/inválido | arquivo falta ou `base` não é SemVer `MAJOR.MINOR.PATCH` | `resolve-version` falha; nenhum build roda; mensagem pede commit corrigindo `version.json` |
| Commit de base não encontrado | nenhum commit alcançável de HEAD tocou `version.json`, ou clone raso não contém o commit de base | falha com `base-commit-nao-encontrado` pedindo `fetch-depth: 0`; nunca publica efetiva chutada |
| Base mudou sem CHANGELOG | `version.json` mudou mas `CHANGELOG.md` não tem `## [Unreleased]` promovido nem entrada da base | `resolve-version` falha (modo estrito em mudança de base) |
| Wire divergente | `PROTOCOL_MAJOR`/`MINOR` do checkout irmão ≠ esperado pelo core/engine | falha antes de compilar; grava ambas as wires nos metadados |
| Checkout irmão sem ref/pin | `actions/checkout` sem `ref` resolvido ou token sem acesso; em release, tag esperada ausente | falha com `sibling-ref-unresolved`; nunca segue com `main` implícito silencioso em release |
| Cron sem permissão de leitura | `schedule` sem `actions: read` ou arquivo fora da default branch | cron falha visível sem buildar; CI de push não é afetado; mensagem indica mover o arquivo para `develop` ou conceder `actions: read` |
| URL privada para canal público | tentar publicar Winget/tap com asset de repo privado | validação local falha antes do PR (`Error-Installer-Availability` seria o erro no Winget); exige URL pública da spec irmã |
| Minutos estourados / runner indisponível | `package-*` cancela ou excede timeout | testes continuam válidos; empacotamento pode ser re-disparado por dispatch sem re-tag |
| Artefato sem assinatura | MSI/NSIS sem certificado; DMG ad-hoc sem notarização; MSIX opt-in sem cert | publica como `unsigned`/`ad-hoc` + aviso (MSIX só no job opt-in); instalação exige developer mode / `xattr` (estado atual em `distribuicao.md:131-138`); Store/Winget bloqueados até haver assinatura + URL pública |
| Manifest local fora da base | `package.json` ou `tauri.conf.json` com versão ≠ `version.json` | `resolve-version --check` local e o job falham; a base é a única fonte |
| Clone raso sem histórico | `git rev-list --count <base-commit>..HEAD` retorna erro | falha pedindo `fetch-depth: 0`; nunca publica efetiva ambígua |

## 10. Migração e compatibilidade

Sem quebrar a `main` em `1.0.0`:

1. Adicionar `version.json` com `{"base": "1.0.0"}` no `talune-client` sem
   mudar nenhum manifesto; `resolve-version` entra no `ci.yml` em modo
   observação (só imprime e compara com `1.0.0`).
2. Atualizar ADR 0003 (tabela + nota de que a efetiva por commit deriva do
   commit de base e não é tag) e a
   skill `talune-release-and-versioning` (seções 5, 6 e 8: job de versão, gate
   de artefatos, cron semanal, erros `version.json ausente/inválido` e
   `base-commit-nao-encontrado`).
   Sem isso, manifesto e tabela divergem e a release bloqueia pela regra atual.
3. Manter `build-windows.ps1` no MSI/NSIS (`build-windows.ps1:34`); `build-msix.ps1`
   passa a ser chamado só pelo job opt-in, aceitando a versão efetiva por
   parâmetro/env em vez de ler só o `tauri.conf.json`; manter o fallback atual
   (`build-msix.ps1:117-123`) até o CI passar a injetar.
4. Mudar `build-mac.sh` para aceitar `TALUNE_VERSION_EFETIVA` com fallback para
   o `tauri.conf.json` (`build-mac.sh:112`); manter saída `dist/homebrew`.
5. Ativar `package-windows` (MSI/NSIS) + `package-macos` sob gate D6; MSIX fica
   em job opt-in separado; `release-macos.yml` continua como dispatch manual
   até o novo fluxo provar 2–3 releases.
6. Mudança de base (`1.0.0` → `2.0.0`): um commit de release por repo
   na ordem protocolo → core → áudio → cliente, CHANGELOG promovido, tabela do
   ADR atualizada, CI verde, tags do dono. No cliente, a distância zera no
   próprio commit que muda `version.json` para `2.0.0` (`distância = 0`,
   efetiva `2.0.0`); a tag `v2.0.0` posterior só confirma a promessa pública.
7. Cron semanal: criar o workflow na default branch (`develop` hoje) com
   `contents: read` + `actions: read`; não mudar a default para `main` sem ADR
   próprio, pois o fluxo feature → develop → staging → main
   (`../AGENTS.md:182`) depende dela.

Compatibilidade: consumidores por path não quebram porque a base commitada
continua SemVer válida; a efetiva nunca é commitada. Downgrade da base exige
nova tag do dono, nunca edição da tag publicada.

## 11. Comandos, estrutura, estilo e fronteiras

Comandos (gate local, ordem do `talune-client/AGENTS.md` §4):

```powershell
npm ci
npm run check
npm run test
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Mais o verificador novo, sem gastar CI: resolver a versão localmente e conferir
nomes de artifact por regex (detalhe de implementação fora desta spec; a
interface é `base → efetiva → nomes`, testável offline).

Estrutura envolvida (sem criar nada nesta spec além de `version.json` futuro):

```text
talune-client/
  version.json            # novo, fonte da base: {"base": "1.0.0"}
  package.json            # continua na base
  src-tauri/tauri.conf.json
  src-tauri/Cargo.toml
  engine/Cargo.toml
  packaging/homebrew/talune.rb   # modelo; CI gera o final com SHA real
  packaging/msix/AppxManifest.xml  # só job opt-in
  scripts/build-mac.sh / build-windows.ps1 / build-msix.ps1 (opt-in)
  .github/workflows/ci.yml / release-macos.yml (+ cron na default branch)
```

Fora do cliente (spec irmã): repo público do tap (`homebrew-talune`),
repo/URL pública de assets, PR no `microsoft/winget-pkgs`, conta da Store.

Estilo: nenhum comentário novo em código; a spec é documentação e não toca
código. Nomes se explicam (`base`, `efetiva`, `distância`, `build-metadata`).

Fronteiras:

- Sempre: Conventional Commits, gate local verde, sem segredo em doc/log,
  sem fork de tipo do protocolo, versão visual só de token quando for UI.
- Perguntar antes: nova dependência sem checar licença, afrouxar CSP ou
  capability, trocar roteador/shell, publicar tap, adicionar secret, assinar.
- Nunca: commitar segredo/URL assinada/token, `unwrap`/`panic` em produção,
  push direto na `main` fora de staging/release, tag pelo CI, reescrever tag.

## 12. Testes e verificação sem gastar minutos

1. Derivação offline: dado `base` + histórico sintético com N commits após o
   commit de base, a função de resolução devolve `PATCH+N` e MSIX opt-in com 4
   partes; no próprio commit de base devolve a base (`distância 0`); sem
   `version.json` ou sem commit de base, falha com o erro correspondente.
2. Nomes: regex sobre `Talune_<efetiva>_<arch>.(dmg|msi|exe|msix)` e sobre o
   cask (`version "<efetiva>"`, `sha256 "<64 hex menos :no_check>"`,
   URL pública contendo a efetiva); manifest Winget com `InstallerUrl` pública
   e `InstallerSha256` (só checagem de forma, sem baixar).
3. Job `resolve-version` em modo `--check` no gate local: imprime
   `base/base_commit/efetiva/msix/sha` e falha se manifesto local divergir da base.
4. Prova de custo: o CI loga `artefatos: pulados (gate)` vs `artefatos: ativos
   (base-mudou|trailer|semanal|dispatch)` em todo push, permitindo auditar quantos
   pushes teriam construído sem gastar runner.
5. Cron sem gastar: simular "último sucesso >7 dias" vs "≤7 dias" e "mesmo SHA"
   offline; o cron real só builda no caso >7 dias com novidade.
6. Ponta a ponta só sob gate: um `workflow_dispatch` com `base` de teste gera
   MSI/NSIS + DMG de prova (`unsigned`/`ad-hoc`) e o cask com SHA real, sem tag;
   MSIX só no job opt-in.

## 13. Decisões tomadas e o que ainda depende do dono

Decidido com as respostas (não reabrir sem motivo):

- `version.json` como fonte, conteúdo mínimo `{"base": "1.0.0"}`.
- CI sempre; artefatos sob gate `base-ou-trailer-ou-semanal-ou-dispatch`.
- MSI/NSIS primário; MSIX opt-in.
- Tap público para CLI; cask local como fallback.
- Winget antes da Store (ambos exigem URL pública).
- Irmãos: `main` no CI rápido, tags pinnadas no release.

Ainda depende do dono (nada disso bloqueia a implementação do versionamento):

1. Criar o repo público do tap e o destino público dos assets (ver spec irmã;
   sem URL pública, Winget/tap ficam em modo local/artifact).
2. Conta individual na Store (gratuita para individual desde set/2025 — fato
   fornecido, não verificado; empresa pode ter taxa: verificar no Partner
   Center) e `Publisher` final.
3. Certificado de assinatura (se quiser MSIX opt-in ou instaladores assinados;
   sem ele, tudo segue `unsigned`/`ad-hoc`).
4. Confirmar que o cron semanal mora na `develop` (default atual) fazendo
   checkout da `main`, sem mudar a default branch.
5. PR no `microsoft/winget-pkgs` quando houver URL pública + SHA (ver spec irmã).

## 14. Alternativas consideradas e descartadas

- Variável de Actions como única fonte: descartada como primária porque não é
  versionada, exige permissão de org para auditar e não funciona offline; mantida
  só como override de dispatch.
- `version.base` na raiz do workspace: descartado porque a raiz versiona só
  meta e ignora os repos (`../AGENTS.md:164`); cada repo precisa da sua base
  commitada no próprio Git.
- Tag por commit / bump automático cross-repo pelo CI: descartado porque viola
  ADR 0003 (tag exige CHANGELOG + CI verde + dono), cria loop de CI e reescreve
  a promessa pública a cada push.
- Efetiva com sufixo `+sha`/`-next.N`: descartado para bundles porque
  Tauri/MSI/DMG esperam numérico e o comportamento com `+build` é não
  verificado; SHA vai para metadados, não para o número.
- CalVer/nightly (`2026.11.12+N`): descartado porque quebra a promessa SemVer
  `1.0.0` já declarada e as duas linhas do ADR 0003.
- Artefatos em todo push sem gate: descartado como padrão pelo custo (~$0,72–1,03
  por push; $12 em ~12–17 pushes); mantido apenas como opção explícita do dono.
- MSIX como formato primário: descartado pelos custos de SDK + certificado +
  script próprio, sem ganho sobre MSI/NSIS para Store/Winget; MSIX fica opt-in.
- `GITHUB_RUN_NUMBER` como PATCH: descartado como primário por não
  ser reproduzível localmente; mantido como alternativa documentada.
- Irmãos sempre em `main` nos artefatos: descartado como padrão por falta de
  reproducibilidade; `main` fica no CI rápido, tags pinnadas no release.

## 15. Critérios de sucesso

- [ ] `version.json` com a base existe e `resolve-version` imprime a mesma
  efetiva localmente e no CI para o mesmo SHA, com `distância 0` no commit de
  base.
- [ ] Todo push na `main` loga `base/base_commit/efetiva/msix/sha` e a decisão
  do gate; só `main` dispara pipeline de push.
- [ ] MSI/NSIS, DMG e cask gerado carregam a efetiva no nome; MSIX (opt-in) tem 4
  partes; cask de release não contém `:no_check`.
- [ ] Nenhum commit intermediário cria tag ou entrada de release no CHANGELOG.
- [ ] `version.json` ausente/inválido, commit de base não encontrado, wire
  divergente e manifesto fora da base falham cedo com mensagem acionável.
- [ ] Cron semanal só builda com último sucesso >7 dias e novidade; sem push,
  sem loop.
- [ ] Tabela de custo visível no CI; artefato em todo push, se pedido, mostra o
  consumo projetado dos $12.
