# Spec: Orquestração de modelos por papel no OpenCode

Data: 2026-11-09. Tipo: config de orquestração, sem código de produto.
Origem: `talune-design/docs/plans/2026-11-09-plano-mestre.md` §"Regras de orquestração (do dono)".
Local: raiz meta usa `tasks/` hoje para specs; esta spec inaugura `docs/specs/` na raiz (espelha `docs/specs` de cada repo de produto).

## ASSUMPTIONS

1. Sessão de trabalho roda no OpenCode; orquestrador escolhe `model` por subagente.
2. IDs abaixo vêm de `opencode models` + `modelos-opencode.md` medidos em 2026-11-09; provedor pode renomear.
3. `claude -p "/usage"` existe nas duas contas Claude (dono afirma; não executado aqui para não gastar cota).
4. `CLAUDE_CONFIG_DIR` alterna conta Claude (doc oficial: dir alternativo guarda settings, sessão, plugins).
5. Nenhum segredo entra em agente, spec, commit ou log (regra de produto).

## Objective

Roteamento fixo papel → modelo → skills (§13 do `AGENTS.md` raiz), materializado como agentes OpenCode nomeados por papel, com medição de cota Claude em duas contas e fallback DeepSeek. Sucesso: qualquer sessão futura delega sem adivinhar modelo; Claude caro só onde a regra manda.

## Tech Stack

- OpenCode com agentes Markdown (`mode: subagent`, campo `model: provider/model[#variant]`).
- Provedores ativos: `opencode-go` (pago), `opencode` (free), `claude-luciana`, `claude-agent`, `antigravity-shim`, `meta` (desabilitado no `opencode.jsonc` — ver questão aberta 1).
- CLI `claude` para medição de uso; `opencode models` para IDs.

## Commands

```sh
opencode models | grep -Ei "deepseek|glm|muse|claude|anthropic"
command -v claude opencode
CLAUDE_CONFIG_DIR=~/.claude-mletras claude -p "/usage"
CLAUDE_CONFIG_DIR=~/.claude-luciana claude -p "/usage"
```

## Project Structure

```text
.opencode/agents/<papel>.md   → agente por papel (NOVO, ver questão aberta 2)
~/.config/opencode/agents/     → hoje só cavecrew-* (investigator/builder/reviewer)
~/.config/opencode/opencode.jsonc → providers + plugins (sem seção agents hoje)
docs/specs/                    → esta spec (NOVO na raiz)
modelos-opencode.md            → catálogo de modelos/preços (atualizar se IDs mudarem)
```

## Tabela papel → modelo → skills

Skills da §13 do `AGENTS.md` raiz, inalteradas. Só o modelo é fixado.

| Papel | Modelo OpenCode | Skills (§13) |
|---|---|---|
| Svelte cliente | `opencode-go/deepseek-v4.1-flash` | `svelte-core-bestpractices`, `svelte5-best-practices`, `svelte-code-writer`, `talune-css`, `modern-css`, `test-driven-development` |
| Rust shell Tauri | `opencode-go/deepseek-v4.1-flash` | `tauri-development`, `rust-best-practices`, `rust-patterns`, `security-best-practices`, `test-driven-development` |
| Investigação sistema | `opencode-go/glm-5.3-flash` | nenhuma de linguagem; leitura + `debugging-and-error-recovery` se for bug |
| Spec/análise/revisão | `opencode-go/muse-spark-1.3-contributor` | spec: `spec-driven-development`, `documentation-and-adrs`, `planning-and-task-breakdown`; revisão: `code-review-and-quality` (+ `doubt-driven-development` se alto risco) |
| Core/protocol difícil | `claude-luciana/claude-sonnet-5-5` primeiro; `claude-luciana/claude-opus-5-5` se Sonnet falhar | `rust`, `rust-best-practices`, `rust-patterns`, `rust-async-patterns`, `rust-testing`, `test-driven-development`, `clean-architecture`, `api-and-interface-design`, `security-best-practices` |
| Revisão pesada | `claude-luciana/claude-opus-5-5` (ou via `antigravity-shim/claude-opus-5-5-high`) | `code-review-and-quality`, `doubt-driven-development` |
| Áudio nativo | `opencode-go/deepseek-v4.1-flash` (rotina); `claude-luciana/*` se DSP/FFI difícil | `rust`, `rust-engineer`, `rust-async-patterns`, `rust-testing`, `security-best-practices` |
| Fallback geral | `opencode-go/deepseek-v4.1-flash`; custo zero: `opencode/deepseek-v4.1-flash-free` | mesmas do papel |

Exceções vigentes (§13, valem em todo papel): `test-driven-development` em quem escreve código; merge mecânico só `git-workflow-and-versioning`; nunca `svelte-runes`; nunca `auth-implementation-patterns` no cliente.

## Como materializar

Um arquivo por papel em `.opencode/agents/` (ou `agents:` no `opencode.jsonc`). Formato verificado na doc oficial do OpenCode:

```md
---
description: Implementa UI Svelte 5 do cliente
mode: subagent
model: opencode-go/deepseek-v4.1-flash
---

<prompt de sistema: papel, skills obrigatórias, limites R1–R8>
```

Arquivos propostos: `svelte-ui.md`, `tauri-shell.md`, `sys-investigator.md`, `spec-analyst.md`, `core-rust.md`, `reviewer-claude.md`, `audio-rust.md`. Sem segredo no corpo: providers usam `dummy`/shim local; credencial fica em `CLAUDE_CONFIG_DIR` por conta, fora do repo.

## Medição de uso Claude (duas contas)

1. Duas dirs: ex. `~/.claude-mletras` e `~/.claude-luciana` (nomes a confirmar pelo dono).
2. Antes de tarefa que exija `claude-luciana/*` ou `claude-agent/*`: rodar `/usage` nas duas via `CLAUDE_CONFIG_DIR=<dir> claude -p "/usage"`.
3. Balancear: usar conta com mais cota restante; registrar qual foi usada na mensagem de handoff.
4. Regra de fallback: cota baixa nas duas OU tarefa fora de core/protocol difícil → `opencode-go/deepseek-v4.1-flash`; dúvida de qualidade → `opencode-go/muse-spark-1.3-contributor` antes de Claude.
5. Nunca imprimir token/credencial; só percentuais restantes.

## Automatizável vs manual

- Automatizável: arquivos de agente com `model` fixo; orquestrador escolhe agente por papel sem perguntar; `opencode models` em cron/manual para detectar ID morto.
- Manual (fica com dono): medir `/usage` e escolher conta; criar tag/MAJOR; aprovar spec (gate spec-driven-development); decidir `.opencode/` versionado ou global (questão 2); reabilitar `meta/muse-spark` vs usar `opencode-go/muse-spark` (questão 1).

## Boundaries

- Always: citar ID exato `provider/model`; delegar por agente nomeado, não por prompt avulso; respeitar §13 e R1–R8.
- Ask first: trocar modelo de um papel; adicionar novo agente; versionar `.opencode/` na raiz.
- Never: credencial em repo/spec/log; Claude caro para Svelte/shell/investigação; `svelte-runes`; auth no cliente; commit nesta task (só markdown).

## Success Criteria

- [ ] 7 agentes criados com `model` da tabela; `subagent` lança sem override manual.
- [ ] Tarefa Svelte/shell/investigação nunca consome Claude (auditoria de 1 semana).
- [ ] Procedimento `/usage` executado 3 vezes com conta registrada.
- [ ] `modelos-opencode.md` confere com `opencode models` (ou diverge com motivo).
- [ ] Dono respondeu questões 1–4.

## Open Questions

1. `meta/muse-spark-*` está `disabled` no `opencode.jsonc`; usar `opencode-go/muse-spark-1.3-contributor` para specs? Preço igual (0.1/0.2). Confirmar.
2. Agentes ficam em `.opencode/agents/` versionado na raiz (hoje só `~/.config`, e `.opencode` não está na lista versionável do §8)? Se versionar, atualizar `AGENTS.md` §8.
3. Nomes das `CLAUDE_CONFIG_DIR` das contas MLetras/Luciana e quem mede (orquestrador ou dono)?
4. `claude-agent/*` (outra conta?) vs `claude-luciana/*`: qual é MLetras, qual é Luciana?
5. Limiar numérico de "cota baixa" que dispara fallback (% ou tokens)?
