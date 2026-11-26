# Spec: autenticação por device flow (v1.5)

Data: 2026-10-31. Status: contrato histórico. O device flow atende catálogo e
TV; ele não recebe escopo de playback. O login de playback é `flow:"external"`
da v1.7 ([spec](2026-11-01-auth-external.md)). O transporte FFI da §5 é
histórico: o mobile usa o core no processo, sem `talune-ffi` (ADR 0004 da raiz).
Base: `develop` `0b80d24`.
Branch: `feat/protocol-v1.5-auth`. Mudança aditiva; não quebra v1.0–v1.4.

## 1. Objetivo

Permitir que o cliente único, nos cinco alvos, entre e saia da conta TIDAL pelo
contrato, sem que token, `device_code` ou URL assinada cruzem a fronteira.

Hoje o engine só sobe com sessão pré-existente no cofre e `auth.status` responde
`unsupported_method`. Nenhum cliente consegue fazer login.

## 2. Decisões

| Decisão | Escolha | Motivo |
| --- | --- | --- |
| Fluxo do v1.5 | device flow (RFC 8628) | catálogo, TV e validação de sessão; não recebe playback |
| Fluxo com redirect | fora do v1.5; reservado à capability `auth.external` | exige URL scheme, `ASWebAuthenticationSession` ou intent por plataforma |
| Quem abre o navegador | o cliente | abrir URL é ação de plataforma; o core não imprime nem abre navegador |
| Onde vive o segredo | core e `SecretStore` da plataforma | invariante: UI nunca vê token |
| Valor extensível | string, nunca enum fechado | regra 4 do `AGENTS.md` |

## 3. Superfície nova

### 3.1 Métodos

| Método | Params | Resultado |
| --- | --- | --- |
| `auth.login` | `flow` opcional, default `device` | `AuthChallenge` |
| `auth.logout` | — | ok |
| `auth.status` | — | `AuthState` (já existe em v1.2) |

`AuthChallenge`:

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `login_id` | string | sim | identificador opaco do login em curso |
| `flow` | string | sim | `device` |
| `user_code` | string | sim | exibido ao usuário |
| `verification_uri` | string | sim | URL pública de verificação |
| `verification_uri_complete` | string | não | URL com o código embutido, quando o serviço fornece |
| `expires_in` | inteiro | sim | segundos até expirar |
| `interval` | inteiro | sim | segundos informativos entre tentativas do servidor |

O `device_code` nunca entra no wire. `verification_uri` e `user_code` são
públicos por desenho do RFC 8628 e não contam como segredo.

`AuthState` ganha o campo opcional `pending` (booleano), verdadeiro enquanto há
login em curso.

### 3.2 Evento

`auth.changed`, com `seq` como os demais.

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `state` | string | sim | `pending`, `logged_in`, `logged_out` ou `failed` |
| `login_id` | string | não | presente em `pending` e `failed` |
| `reason` | string | não | presente em `failed`: `expired`, `denied`, `cancelled`, `network` ou `internal` |
| `auth` | `AuthState` | não | presente em `logged_in` e `logged_out` |

Cliente trata `state` e `reason` desconhecidos como estado genérico de falha ou
de saída, sem erro.

### 3.3 Capabilities

Hello do servidor passa a anunciar `auth` e `auth.device`. Cliente que não vê
`auth` esconde a tela de login e usa só `auth.status` se existir.

### 3.4 Erros

Nenhum código novo.

| Situação | Código |
| --- | --- |
| `flow` sem capability correspondente | `unsupported_capability` |
| método de catálogo, busca ou playback sem sessão | `unauthorized`, `retryable: true` após login |
| falha ao falar com o serviço de auth | `internal` ou `rate_limited` conforme a origem |

## 4. Comportamento

1. O engine sobe sem sessão. Estado inicial: `logged_out`. `ping`, `status`,
   `auth.*`, `devices.list` e `cache.*` respondem normalmente. Os métodos que
   dependem de conta respondem `unauthorized`.
2. `auth.login` inicia o device flow no core, devolve o `AuthChallenge` e emite
   `auth.changed` com `state: pending`.
3. O core faz o polling do endpoint de token. O cliente não faz polling.
4. Ao concluir, o core grava os tokens no `SecretStore` da plataforma e emite
   `auth.changed` com `state: logged_in` e `auth`.
5. Falha, expiração, negação ou cancelamento emitem `auth.changed` com
   `state: failed` e o `reason` correspondente.
6. `auth.login` com login pendente e não expirado é idempotente: devolve o mesmo
   `AuthChallenge`. Isso cobre reconexão do cliente e dupla chamada.
7. `auth.login` com sessão ativa inicia novo login; a sessão atual só é
   substituída se o novo login concluir.
8. `auth.logout` cancela login pendente, revoga a sessão no serviço de forma
   best-effort, apaga os tokens locais e emite `auth.changed` com
   `state: logged_out`. É idempotente: sem sessão e sem login pendente, devolve
   ok e não emite evento.
9. Refresh de token é interno ao core. Perda de sessão por refresh inválido
   emite `auth.changed` com `state: logged_out`.

## 5. Paridade entre transportes

> Nota de topologia (2026-11-04): a coluna FFI desta tabela é histórica. O
> mobile roda o core no processo atrás do plugin Tauri, sem `talune-ffi`
> (ADR 0004 da raiz); a paridade de comportamento continua exigida.

| Aspecto | IPC (Windows) | FFI (macOS, iOS, Android; histórico) |
| --- | --- | --- |
| `auth.login` | request/response | `auth_login()` devolve o desafio |
| `auth.changed` | evento JSON Lines | callback, convertido em `AsyncStream` ou `Flow` |
| Abrir `verification_uri` | cliente, por plataforma | app, por plataforma |
| Cofre | DPAPI (Windows), Secret Service (Linux) | Keychain, Keystore |

A semântica e a ordem de eventos são idênticas. A conformidade é provada pelos
mesmos fixtures, não por tipo compartilhado (ADR 0002 local, histórico).

## 6. O que a spec exige do core

O core vive em outro repositório; estes itens bloqueiam a implementação e entram
em spec própria lá.

1. Separar `login_device` em duas etapas: iniciar e devolver o desafio; concluir
   em tarefa assíncrona cancelável. O core não imprime nada e não abre navegador.
2. Injetar o `SecretStore` em `Auth::refresh`, para que nenhum caminho grave pelo
   `default_store`.
3. Emitir os estados `pending`, `logged_in`, `logged_out` e `failed` por um
   canal que os transportes (IPC no Windows e core no processo no mobile)
   consumam.
4. Suportar `Auth` sem sessão sem derrubar o processo.

## 7. Compatibilidade

- Servidor v1.5 com cliente v1.4: o cliente ignora `auth.changed`, `pending` e
  as novas capabilities.
- Cliente v1.5 com servidor v1.4: recebe `unsupported_method` em `auth.login` e
  não vê `auth`; deve mostrar mensagem de engine desatualizado.
- Fixtures v1.0–v1.4 continuam válidos.

## 8. Fixtures e testes

Novos fixtures, sem token, JWT, URL assinada ou dado de usuário:

| Caminho | Conteúdo |
| --- | --- |
| `fixtures/requests/auth.login.json` | `flow: device` |
| `fixtures/requests/auth.logout.json` | request vazio |
| `fixtures/responses/auth.login.json` | `AuthChallenge` com valores fictícios |
| `fixtures/responses/auth.logout.json` | ok |
| `fixtures/responses/auth.status.json` | já existia; `pending` ausente |
| `fixtures/events/auth.changed.json` | estado `pending` |
| `fixtures/events/auth.changed.logged_in.json` | estado `logged_in` |
| `fixtures/events/auth.changed.failed.json` | estado `failed`, `reason: expired` |
| `fixtures/events/auth.changed.logged_out.json` | estado `logged_out` |
| `fixtures/compat/v1_4/auth.status.json` | `auth.status` v1.4 aceito por parser v1.5 |

Testes:

1. Cobertura: 29 métodos e 12 eventos, cada um com request, response e evento
   com `seq`.
2. Roundtrip de toda a árvore de fixtures.
3. `FakeDaemon`: login determinístico (`pending`, depois `logged_in`),
   idempotência de `auth.login`, `auth.logout` idempotente.
4. Schema rejeita `auth.changed` sem `state` e `AuthChallenge` sem `login_id`.

## 9. Fora de escopo

- `auth.external` (fluxo com redirect).
- `client_credentials`: não serve para playback e não entra no wire.
- Múltiplas contas por usuário do sistema.
- Métodos de catálogo além de busca (álbum, artista, playlist, favoritos):
  spec própria.
- `settings.get` e `settings.set`.

## 10. Critérios de aceite

- [x] `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test` e `cargo test --features fake` verdes.
- [x] `scripts/validate_fixtures.py` valida os novos fixtures contra o schema
      (99 fixtures).
- [x] `docs/methods.md`, `docs/versioning.md`, `docs/status.md` e
      `CHANGELOG.md` atualizados; `docs/errors.md` não muda (nenhum código novo).
- [x] `PROTOCOL_MINOR` = 5 e crate `0.3.0`.
- [x] Nenhum campo, método ou evento existente removido.
- [x] Core implementa o contrato (`LoginManager`, `auth_login`/`auth_logout`/
      `auth_changed`); spec própria no repo do core.
- [ ] Engine Windows integrado à linha principal e app consumindo o contrato.
