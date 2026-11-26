# AGENTS.md — Talune Core

Instruções para agentes de IA e humanos nesta área. Leia
[docs/route.md](docs/route.md) antes de qualquer tarefa.

## 1. Papel desta área

Esta área contém o núcleo portátil do Talune. Ele não contém UI, não
abre dispositivo de áudio e não empacota aplicativo.

Regra de corte: se a mudança precisa de janela, device, driver, permissão de
sistema ou ciclo de vida de app, ela pertence a outra área.

Áreas ativas:

| Repo | Conteúdo |
| --- | --- |
| `protocol/` | contrato versionado, schema e fixtures |
| `audio/` | áudio nativo: sidecar WASAPI, servidor do named pipe, DPAPI, armazenamento de segredo e CoreAudio |
| `design/` | tokens, tipografia e assets |
| `client/` | cliente Svelte 5 + Tauri 2: shell, UI, composition root do engine e áudio nativo de mobile |

As antigas plataformas nativas foram aposentadas e não fazem parte do
workspace.

## 2. Mapa da área

| Caminho | Conteúdo |
| --- | --- |
| `crates/talune-api` | OAuth, tokens, v1/v2, manifests, sessão desktop |
| `crates/talune-library` | SQLite: favoritos, downloads, labels, histórico, fila |
| `crates/talune-playback` | download, cache, decode, DASH e fila |
| `crates/talune-player` | player compartilhado: fila, preload, gapless e recuperação |
| `crates/talune-cli` | binário `talune`, cliente de desenvolvimento |
| `crates/talune-engine-pipe` | transporte do engine: pipe, framing, sessão e supervisor |
| `crates/talune-engine-dispatch` | despacho de domínio portátil (S0+S1: `status`, `queue.get`, `snapshot`; ADR 0004 da raiz) |
| `docs/specs` | specs vivas por domínio |
| `docs/adr` | decisões estruturais |
| `docs/specs/tidal` | operações da API TIDAL usadas pelo produto |

## 3. Comandos

Windows usa MSVC; Linux/macOS usam stable. O build de release é por pacote.

```bash
cargo fmt --all --check
cargo clippy -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player \
  --all-targets -- -D warnings
cargo test -p talune-api -p talune-cli -p talune-engine-dispatch \
  -p talune-engine-pipe -p talune-library -p talune-playback -p talune-player
cargo build --release -p talune-api
```

O build de release por pacote não é redundante: `clippy --all-targets` e
`test` arrastam dev-dependencies, e a unificação de features pode esconder
feature faltando no build real.

## 4. Invariantes

1. Nenhum segredo em commit, log, fixture ou doc. `.env` e `tokens.json` nunca
   entram no Git. Nunca imprimir access token, refresh token, JWT, URL assinada
   ou client secret.
2. Nenhum bypass de Widevine, PlayReady ou FairPlay.
3. `OLD_AES` foi removido do produto. Manifesto cifrado ou protegido recusa
   com erro tipado; sem chave, decifração, CDM ou opt-in.
4. Nenhum comentário novo em código, salvo protocolo complexo e pedido
   explícito. Código se explica por nomes.
5. Spec antes de código. Mudança de comportamento atualiza a spec afetada,
   `docs/status.md` e, quando aplicável, `protocol/`.
6. Nenhum código GPL/AGPL no binário do produto.
7. Mudanças pequenas, commits atômicos, Conventional Commits.
8. O core não recebe tipo de UI, handle de janela ou nome de device.
9. O core não devolve URL assinada. Devolve ticket opaco ao adapter.
10. O core não grava token. Recebe um `SecretStore` da plataforma.

## 5. Ordem de mudança entre áreas

1. `protocol/`: contrato e fixtures.
2. `core/`: implementação e testes.
3. `audio/`: sidecar, servidor do pipe, cofre e CoreAudio.
4. `design/`: tokens e assets quando a mudança toca a UI.
5. `client/`: shell, UI e composition root.

Nunca altere o contrato apenas dentro do cliente. Nunca faça fork local de um
tipo do protocolo.

## Skills

As skills ficam só em `.agents/skills` na raiz, com um único
`skills-lock.json`. Esta área não mantém cópia nem lock próprio.
Invoque a skill relevante antes de tarefa grande: spec, implementação, review,
debug ou release.

## 7. Fluxo

1. Ler `docs/route.md`, `docs/status.md` e a spec do domínio.
2. Escrever ou ajustar a spec quando o comportamento muda.
3. Implementar em fatia pequena com teste.
4. Rodar fmt, clippy e test.
5. Atualizar status e rota.

## 8. Regra no core, encenação no cliente

A regra dura de camada está no ADR 0005 da raiz
(`docs/adr/0005-hard-layer-rule-client-vs-rust.md`), com as regras R1 a R8. Aqui
valem em especial: fila, `previous` e `next`, repeat, shuffle, volume efetivo,
decisão de qualidade e normalização de metadados moram nesta área (R1, R2, R6);
na dúvida, a regra vem para o Rust (R7).

O produto tem um cliente só: Svelte 5 sobre Tauri 2, nos cinco alvos. A
paridade entre clientes deixou de ser o risco. O risco é a regra escorregar do
core para o cliente, porque não existe um segundo cliente para discordar.

- Regra que vale para mais de um alvo mora aqui, não no cliente: catálogo,
  auth, fila, decode, playback e o despacho de domínio
  (`talune-engine-dispatch`).
- O cliente só encena o estado que vem pelo contrato; texto, layout, atalho,
  composição de tela e ciclo de vida de app ficam no cliente.
- O composition root do cliente injeta dispatch e áudio. Ele não mapeia método,
  não valida parâmetro de domínio e não implementa catálogo, auth, fila ou
  decode.
- O transporte muda por plataforma — named pipe no Windows, core no processo
  atrás do plugin Tauri no mobile — mas o comportamento não.
- Feature que muda comportamento entra na spec e nos testes desta área antes
  de chegar ao cliente.
- O que depende de áudio, device, janela, permissão de sistema ou ciclo de vida
  fica na camada nativa: `audio/` no desktop e plugin do cliente no
  mobile. WASAPI e CoreAudio podem divergir sem quebrar a experiência.
- Recurso do TIDAL — auth, catálogo, biblioteca, faixa e fila — é implementado
  uma vez aqui e consumido pelo cliente nos cinco alvos. Bug corrigido aqui
  corrige os cinco; não reimplemente no cliente.

## 9. Condições de parada

Pare e pergunte antes de:

- tocar em `.env`, `tokens.json`, `Cargo.toml`/lock ou histórico do Git;
- introduzir constante de credencial no código;
- implementar decryption de áudio ou reativar `OLD_AES`;
- mudar redirect URI ou scopes;
- usar `unwrap()`/`panic!` em caminho de produção;
- mover código entre áreas sem atualizar dependências e CI;
- iniciar UI ou áudio de plataforma dentro desta área.

## 10. Bloqueios conhecidos

- **Access tier**: app de desenvolvedor recebe preview de 30 s
  (`FULL_REQUIRES_HIGHER_ACCESS_TIER`); v1 exige `r_usr`, internal-only.
- **Modo legado**: depende de sessão do desktop oficial; token expira em ~4 h.
- **Áudio**: DASH FLAC usa streaming por segmento (opt-in `StreamMode::Streaming`,
  ring PCM de 3 s); BTS legado segue sem `Range`. Default continua `Buffered`.
- **Plataforma**: o sidecar WASAPI, o servidor do named pipe e o DPAPI vivem em
  `audio/windows`; o CoreAudio vive em `audio/apple`. O controller
  e o composition root do Windows migram para o `client/`. A validação foi
  feita no código hoje arquivado: CoreAudio em macOS em 2026-10-29/30 (shared;
  streaming DASH 16/44, 96/24 e 192/24); WASAPI shared com `Streaming` em
  2026-10-30; exclusive/DAC pendente.

## 11. Shell

Windows tem Coreutils for Windows (`winget install Microsoft.Coreutils`). Use
os comandos Unix nativos no PowerShell: `ls`, `cat`, `grep`, `find`, `xargs`,
`sort`, `tee`, `head`, `tail`, `wc`. Não traduza para `Get-ChildItem`,
`Select-String` ou cmdlets equivalentes.

Se um alias do PowerShell interceptar, chame `ls.exe`/`grep.exe` ou remova o
alias. `NUL` substitui `/dev/null`. O escape do PowerShell é crase, não `\`.
`dir`, `more`, `expand`, `kill`, `timeout` e `whoami` não são fornecidos.

## Git e branches

- Trunk-based: `main` e branches curtas. `develop`, `staging` e `release/*`
  foram aposentados no ADR 0006.
- PR para `main`; um PR vira um commit por squash. Não commite nem faça push
  direto em `main`.
- CI em PR (Linux) e em push na `main` (Windows/macOS por filtro de caminho);
  os workflows ficam na raiz.
- Release é uma tag `vX.Y.Z` na `main`; não crie tag por área.
- Conventional Commits; não use `--no-verify`.

## Modelos e custo

Teto por 1M de tokens: input **$1,50** e output **$2,50**. Modelo acima do teto não entra em agente, default ou fallback.

| Contexto | Modelo |
|---|---|
| Leitura e análise em massa | `opencode/deepseek-v4.1-flash-free` |
| Código geral | `opencode-go/deepseek-v4.1-flash` |
| Patch pequeno/médio | `opencode-go/qwen3.8-flash` |
| Terminal/DevOps | `opencode-go/glm-5.3-flash` |
| Contexto >200K, PDF ou imagem | `antigravity-shim/gemini-4-argon-high` |
| Tarefa difícil | `opencode-go/deepseek-v4.1-flash#xhigh` |

- Nunca use `opencode-go/gemini-4-argon`. Custa $2/$10 por 1M.
- Rota de assinatura (`claude-agent`, `claude-luciana`, `antigravity-shim`) consome cota. Não é `$0`.
- Nomeie o modelo no prompt do subagente. O modelo é fixo no frontmatter.
- `max` só com pedido explícito.
