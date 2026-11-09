# Spec: scrobble Last.fm no composition root (Windows e macOS)

## Estado

O core do scrobble existe e está pronto. O que falta é só a fiação no
root (nenhum root chama `with_scrobble`) mais a UI Fatia 6.

Pronto no core:

- Cliente Last.fm (`talune-core/crates/talune-api/src/lastfm.rs`):
  chave por env `TALUNE_LASTFM_API_KEY`/`TALUNE_LASTFM_API_SECRET`
  (`:18-19`), `from_env` devolve `None` com chave vazia ou ausente
  (`:205-212`), sessão na conta `lastfm.session` do cofre com
  load/save/clear (`:17`, `:171-187`), `updateNowPlaying` (`:268-276`) e
  `track.scrobble` com timestamp (`:278-289`), URL de autorização só com
  chave pública e callback (`:223-229`), limiar metade-ou-4-minutos com
  mínimo de 30 s em `should_scrobble` (`:21-22`, `:341-343`, teste
  `:641-649`).
- Serviço (`talune-core/crates/talune-engine-dispatch/src/scrobble.rs`):
  login com callback de loopback 127.0.0.1 em porta efêmera
  (`:105-143`), token do callback trocado por sessão salva no cofre
  (`:204-237`), `complete` exige autorização (`:261-289`), `logout`
  limpa pendências e sessão (`:291-302`), fila via `enqueue_scrobble`
  (`:401-412`), `flush` com `now_playing` (`:436-457`) e pendentes em
  lote de 10 com backoff (`:459-487`, `BATCH_LIMIT` em `lastfm.rs:23`).
- Despacho (`talune-core/crates/talune-engine-dispatch/src/lib.rs`):
  `mod scrobble` (`:28`), campo `scrobble` (`:52`, `None` em `:72`),
  `with_scrobble(store)` constrói do env e desliga sem chave ou sem
  biblioteca (`:156-177`), `with_scrobble_service` para injeção direta
  (`:179-182`), capability `scrobble` por presença (`:218-220`),
  `ensure_started` a cada dispatch (`:248-250`), braço `scrobble.*` com
  `unsupported` explicando o env ausente (`:583-594`).
- Fila (`talune-core/crates/talune-library/src/lib.rs`): tabela
  `scrobbles` (`:72-82`), índice de pendentes (`:102`), backoff
  exponencial de 60 s a 1 h (`:109-110`, `:1044-1062`), leitura com
  `next_attempt_ms` (`:1014`), schema v6 (`:108`).
- Contrato e UI: wire 1.19 com os quatro métodos e capability
  (`talune-protocol/src/lib.rs:292,312,369-372,429-432`), fixtures
  `scrobble.*` e `FakeDaemon`, Fatia 6 em
  `talune-design/docs/plans/2026-11-09-client-wire-1-19.md:225-244`.

O player já alimenta o serviço, sem fiação extra no root: o serviço
assina os eventos do player sozinho (`scrobble.rs:304-330`, via
`ensure_started` em `lib.rs:248-250`), observa `TrackStarted`/`Position`
e esquece em `STOPPED` (`:332-369`), resolve metadados via catálogo
quando o evento não traz artista/título (`:371-381`) e dispara
`now_playing` no primeiro flush (`:436-457`). O limiar é o
`should_scrobble` do core (`:36-51`). O root só precisa injetar o
serviço com `with_scrobble`; nada de evento precisa passar pelo root.

Falta:

1. **Fiação no root** (esta spec): nenhum root chama `with_scrobble`
   (`grep` em `talune-client/engine/src` retorna zero). Pontos:
   `talune-client/engine/src/root.rs:335-340` (Windows) e
   `talune-client/engine/src/mac.rs:74-79` (macOS), ambos via
   `crate::media::equip` (`talune-client/engine/src/media.rs:92-111`).
2. **UI Fatia 6** (`talune-design/docs/plans/2026-11-09-client-wire-1-19.md:225-244`).

## Objective

Ligar o scrobble nos dois composition roots com um único ponto
compartilhado, de modo que a capability `scrobble` seja anunciada quando
o env existe e esteja ausente quando não existe, sem segredo em commit,
log, fixture, doc ou WebView. Sucesso: `server_options` (Windows) e
`capabilities()` (macOS) incluem `scrobble` só com env; sem env,
`scrobble.*` responde `unsupported_method` com o motivo de
`lib.rs:587-592` e a UI esconde a seção (R8).

## Contexto verificado no código

- `talune-client/engine/src/media.rs:92-111`: `equip` injeta capas,
  settings e biblioteca nos dois roots; não conhece cofre nem env.
- `with_scrobble` precisa de `Arc<dyn SecretStore>` e lê o env sozinho
  (`lib.rs:156-159`); sem chave ou sem biblioteca, devolve `self`
  inalterado.
- Windows: `SecretVault::open` + `VaultBridge` em
  `root.rs:297-301`; bridge adaptada ao trait do core em `:81-105`;
  `Auth::new` recebe a bridge em `:303`.
- macOS: `default_store()` (Keychain no mac) em `mac.rs:42`; `Auth::new`
  em `:44`. Migração para `SecretVault` nativo proposta em
  `talune-client/docs/specs/2026-11-09-cofre-macos.md` (opção B).
- `with_library` roda dentro de `equip` antes do ponto de scrobble, logo
  `library_path` (ou `settings_path` como fallback em `lib.rs:160-166`)
  já existe quando `with_scrobble` roda depois.
- Regra de corte: o root injeta, não mapeia método nem valida parâmetro
  de domínio (`talune-client/AGENTS.md` §1).

## Onde ligar

Função irmã em `media.rs`, chamada pelos dois roots. `equip` recebe só
`Dispatcher`, mas `with_scrobble` precisa do cofre; a irmã recebe os dois:

```text
pub fn scrobble(dispatcher: Dispatcher, store: Arc<dyn SecretStore>) -> Dispatcher {
    dispatcher.with_scrobble(store)
}
```

Cada root clona seu `store`/`bridge` antes de `Auth::new` e encadeia:

```text
crate::media::scrobble(crate::media::equip(
    Dispatcher::new(player.clone()) ... .with_api(client, ""),
), bridge_ou_store)
```

Nenhum ramo por SO dentro de `media.rs`: a diferença (DPAPI contra
Keychain) morre na construção do store em cada root. `root.rs:335-340`
e `mac.rs:74-79` ganham uma linha cada; a decisão (env presente?)
continua no core (`lib.rs:156-166`).

## Como o cofre é passado em cada SO

- Windows (`root.rs`): clonar `bridge` (`Arc<dyn ApiSecretStore>`)
  criado em `:299-301` antes de `Auth::new(:303)`; passar o clone a
  `media::scrobble`. Sessão `lastfm.session` cai no `SecretVault`/DPAPI.
- macOS (`mac.rs`): clonar `store` de `default_store()` (`:42`) antes de
  `Auth::new(:44)`; passar o clone a `media::scrobble`. Sessão cai no
  Keychain service `Talune`. Após a spec do cofre, o mesmo clone passa a
  ser a bridge nativa sem mudar esta fiação.

## Comportamento sem env

`with_scrobble` retorna o dispatcher inalterado (`lib.rs:156-159`):
capability ausente, `scrobble.*` responde `unsupported_method` com
"Last.fm não configurado no core: defina ..." (`:587-592`). O serviço
nunca é construído, nenhum socket de callback abre, nenhum log além do
padrão de serviço desligado. Opt-in do usuário continua valendo quando
houver chave: chave habilita a capability, o envio segue a regra do core.

## Tech Stack

Rust no engine do cliente (`talune-client/engine`, `root.rs` cfg
Windows, `mac.rs` cfg macOS, `media.rs` compartilhado), trait
`SecretStore` de `talune-api`, `ScrobbleService` do core. Sem comando
Tauri novo, sem DTO novo, sem WebView tocando segredo ou sessão.

## Commands

```powershell
cd talune-client/engine
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Gate Windows compila `root.rs`; gate macOS compila `mac.rs`. `media.rs`
compila nos dois.

## Project Structure

`talune-client/engine/src/media.rs`: `scrobble` + testes. `root.rs` e
`mac.rs`: clone do store e uma linha de chamada cada. `talune-core`:
nenhum código novo.

## Code Style

Sem comentário novo. Função fina de uma linha, sem `match` de domínio,
sem `unwrap`/`panic` em produção, sem segredo em log ou erro. Chave lida
de env só no core (`LastFmClient::from_env`), nunca serializada no root.

## Testing Strategy

- Sem rede. Teste em `media.rs`: `scrobble` com store de memória e env
  fake injeta e `capabilities()` inclui `scrobble`; sem env, ausente.
  Env fake isolado por teste (chave `fixture-public-key`, nunca real).
- Teste de injeção direta: `with_scrobble_service` com `ScrobbleService`
  de transporte fake (padrão `FakeTransport` de `lastfm.rs:437-484`)
  anuncia a capability sem depender de env.
- Teste de fronteira: varredura de `engine/src` por `TALUNE_LASTFM` em
  log ou DTO falha se a chave cruzar para fora do construtor do core.
- Manual: app sem env não mostra seção Last.fm; com env fake mostra
  desconectado; `scrobble.login` abre o navegador com a
  `verification_uri`.

## Boundaries

- Always: spec antes de código, capability por presença de serviço,
  segredo nunca em commit/log/fixture/doc/DTO/WebView, status e rota
  atualizados.
- Ask first: mudar assinatura de `equip`, nova dependência no engine
  macOS, conta da sessão (`lastfm.session` em `lastfm.rs:17`
  confirmada no código).
- Never: catálogo/auth/fila/decode no cliente, mapear método do wire no
  root, chave ou sessão na wire além do fluxo opaco da 1.19, copiar
  `labs/refs` ou arquivados, GPL/AGPL no binário.

## Success Criteria

- `media::scrobble` é o único ponto de fiação; `root.rs` e `mac.rs`
  ganham uma linha cada, sem ramo próprio.
- Com env: `scrobble` anunciada nos dois SOs; `scrobble.status`
  responde `{ connected: false }` antes do login.
- Sem env: capability ausente, `scrobble.*` → `unsupported_method` com
  o motivo de `lib.rs:587-592`, seção oculta na UI.
- Sessão só no cofre (Windows `SecretVault`/DPAPI; mac Keychain);
  chave nunca em disco fora do cofre, log ou WebView.
- Alimentação intacta: `TrackStarted` → `now_playing` no flush,
  limiar metade/4 min → fila → envio com backoff, sem código novo.
- Gate fmt, clippy e test verdes em `talune-client/engine` nos dois alvos.

## Open Questions

1. O clone do store antes de `Auth::new` é o padrão aceito, ou o dono
   prefere `equip` recebendo o store e fazendo tudo dentro?
2. Como a chave de API chega ao app instalado sem env — build-time,
   cofre gravado no primeiro start, conta própria do usuário?
   Decisão do dono; bloqueia o instalador, não esta fiação.
3. `with_scrobble` exige `library_path` ou `settings_path`
   (`lib.rs:160-166`): confirmar que o fallback para settings cobre o
   primeiro start sem biblioteca.
4. `ensure_started` a cada dispatch (`lib.rs:248-250`) assina eventos
   uma vez (`started` em `scrobble.rs:304-314`): confirmar que o pipe do
   Windows, com dispatcher compartilhado entre sessões, não duplica
   assinatura.
5. Opt-in do usuário é chave em `settings` nova? Nome e padrão precisam
   de spec do core ou já existem?
