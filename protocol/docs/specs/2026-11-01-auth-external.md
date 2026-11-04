# Spec: login externo PKCE (v1.7)

Data: 2026-11-01. Status: contrato implementado no protocolo; a implementação
citada de engine e app Windows é histórica. Na topologia de 2026-11-04, o papel
é do despacho portátil e do composition root do `talune-client`; a §7 descreve
as camadas atuais. Base: `fc710ef`.
Branch: `feat/protocol-v1.7-external`. Mudança aditiva; não quebra v1.0–v1.6.

## 1. Objetivo

Permitir login de playback por Authorization Code + PKCE (S256) sem loopback e
sem deep link: o cliente abre a URL de autorização no navegador do sistema, o
usuário autoriza, e o cliente devolve ao engine a URL final do navegador com
`code` e `state`.

O device flow do v1.5 continua válido para catálogo e TV, mas o TIDAL recusa
`device_authorization` para o client público usado no playback. O login de
playback passa a ser external.

## 2. Decisões

| Decisão | Escolha | Motivo |
| --- | --- | --- |
| Fluxo padrão do app | external | catálogo e playback com a mesma sessão |
| Device | continua, secundário | TV e clientes sem navegador |
| Redirect | externo, colado pelo usuário | sem servidor loopback, sem deep link por plataforma |
| Quem abre o navegador | cliente | ação de plataforma; o core não imprime nem abre navegador |
| Quem troca o code | core | `code_verifier` e tokens nunca cruzam a fronteira |
| `code` de callback | sensível, uso único | não vai para log, fixture real ou disco |
| `state` | obrigatório | CSRF e correlação entre início e conclusão |
| `user_code` no external | string vazia | o campo continua obrigatório no wire; device exige não vazio |
| Valor extensível | string, nunca enum fechado | regra 4 do `AGENTS.md` |

## 3. Superfície nova

### 3.1 Métodos

| Método | Params | Resultado |
| --- | --- | --- |
| `auth.login` | `flow` opcional; `external` nesta versão | `AuthChallenge` |
| `auth.complete` | `login_id`, `callback_url` | `AuthState` |
| `auth.status` | — | `AuthState` |
| `auth.logout` | — | ok |

`auth.complete` é novo na v1.7. `auth.login` com `flow: "external"` devolve:

| Campo | Valor no external |
| --- | --- |
| `login_id` | opaco, o mesmo até concluir ou expirar |
| `flow` | `external` |
| `user_code` | `""` |
| `verification_uri` | URL de autorização PKCE real, com `code_challenge_method=S256`, `code_challenge`, `state`, `client_id`, `redirect_uri` e `scope` |
| `verification_uri_complete` | ausente |
| `expires_in` | `300` |
| `interval` | `0` |

O `code_verifier`, o `device_code` e qualquer token nunca entram no wire.

`auth.complete` recebe a URL final do navegador. `callback_url` contém `code` e
`state`; é dado sensível de uso único. O método não registra a URL em log.

### 3.2 Capabilities

Hello do servidor passa a anunciar `auth.external`, além de `auth` e
`auth.device`. Cliente que não vê `auth.external` usa device ou mostra engine
desatualizado para playback.

### 3.3 Schema

`authChallenge.user_code` relaxa de `minLength: 1` para `minLength: 0` para
aceitar o external. O relaxamento vale só para `flow: "external"`: o device
continua exigindo código não vazio, garantido pelo core e pelo engine. Nenhum
cliente antigo quebra; o tipo Rust continua `String`.

`authCompleteParams` exige `login_id` e `callback_url`, ambos com
`minLength: 1`.

## 4. Fluxo

1. Cliente chama `auth.login` com `flow: "external"`.
2. Core gera `code_verifier`, `code_challenge` S256, `state` e a URL de
   autorização; guarda o pendente com `login_id` e prazo de 300 s; devolve o
   `AuthChallenge`. Não abre navegador e não faz polling.
3. Engine emite `auth.changed` com `state: pending` e repassa o desafio.
4. Cliente abre `verification_uri` no navegador do sistema e mostra a URL.
5. Usuário autoriza. O TIDAL redireciona para `redirect_uri` com `code` e
   `state` na query. O cliente copia a URL final.
6. Cliente chama `auth.complete` com `login_id` e `callback_url`.
7. Core valida `login_id`, prazo, `state` e ausência de `error`; troca o `code`
   pelo token com o `code_verifier`; grava pelo `SecretStore`; atualiza a
   sessão; emite `auth.changed` com `state: logged_in` uma vez.
8. Falha emite `auth.changed` com `state: failed` e `reason`; a resposta de
   `auth.complete` também é erro tipado. O app mostra o motivo do evento e cai
   em falha genérica quando só recebe o erro.

O login pendente é único por engine. `auth.login` com pendente vivo devolve o
mesmo desafio, qualquer que seja o fluxo pedido. `auth.logout` e `cancel_login`
cancelam o pendente e emitem `failed` com `reason: cancelled`.

## 5. Segurança

- `code` de autorização é de uso único; o segundo `auth.complete` com o mesmo
  `login_id` falha sem emitir `logged_in`.
- `state` é comparado em tempo constante pelo fluxo do core; divergência falha
  antes de qualquer chamada de rede.
- `error=access_denied` no callback vira `denied`; `error=...expired...` vira
  `expired`; URL sem `code` vira falha interna.
- A URL de callback não é logada, não é persistida e não aparece na UI depois
  do envio. O core limpa o pendente em sucesso, falha e cancelamento.
- Token, refresh, JWT, `device_code`, `code_verifier` e URL assinada nunca
  chegam à UI nem ao protocolo.
- Fixtures usam valores fictícios; nenhum `code` real.

## 6. Device × external

| Aspecto | Device | External |
| --- | --- | --- |
| Uso | catálogo, TV, cliente sem navegador | playback em desktop e mobile |
| Quem digita | `user_code` na página do TIDAL | nada; só cola a URL final |
| Polling | core | não existe |
| Navegador | cliente abre `verification_uri` | cliente abre `verification_uri` |
| Conclusão | automática no core | `auth.complete` |
| `interval` | segundos do serviço | `0` |
| `user_code` | não vazio | vazio |

## 7. O que cada camada faz

| Camada | Responsabilidade |
| --- | --- |
| Despacho (`talune-engine-dispatch`, planejado) | roteia `flow`, chama `LoginManager`, anuncia `auth.external`, emite `auth.changed` |
| Composition root do Windows (`talune-client`, planejado) | expõe o despacho no named pipe e bombeia os eventos |
| UI do cliente | tela padrão “Entrar com TIDAL”, abre o navegador, mostra a URL, aceita colar a URL final, envia `auth.complete`, limpa o campo, device como opção secundária |
| Core/CLI | `talune login --paste` segue como invólucro de iniciar/concluir |
| Mobile/TV | o plugin do cliente usa `ASWebAuthenticationSession`/Custom Tabs quando existirem; se não houver, cola a URL como o desktop; TV usa device |

## 8. Erros

Nenhum código novo.

| Situação | Resposta | `reason` no evento |
| --- | --- | --- |
| `login_id` inexistente ou expirado | `internal`/`invalid_request` | `expired` ou `internal` |
| `state` divergente | `invalid_request` | `internal` |
| URL vazia ou sem `code` | `invalid_request` | `internal` |
| `error=access_denied` | `internal` | `denied` |
| `invalid_grant` na troca | `internal` | `expired` |
| rede ou 5xx | `internal`, `retryable: true` | `network` |
| params malformados | `invalid_request` | nenhum evento |

## 9. Compatibilidade

- Servidor v1.7 com cliente v1.6: o cliente não vê `auth.external` e usa
  device; `auth.complete` responde `unsupported_method`.
- Cliente v1.7 com servidor v1.6: não vê `auth.external`; a tela cai para
  device ou mostra engine desatualizado para playback.
- Fixtures v1.0–v1.6 continuam válidos; `fixtures/compat/v1_6/hello-server.json`
  prova o hello anterior sem `auth.external`.
- `authChallenge.user_code` vazio é aceito por clientes antigos porque o campo
  continua string.

## 10. Fixtures e testes

| Caminho | Conteúdo |
| --- | --- |
| `fixtures/requests/auth.login.external.json` | `flow: external` |
| `fixtures/responses/auth.login.external.json` | desafio external com URL PKCE fictícia |
| `fixtures/requests/auth.complete.json` | `login_id` e `callback_url` fictícios |
| `fixtures/responses/auth.complete.json` | `AuthState` logado |
| `fixtures/compat/v1_6/hello-server.json` | hello v1.6 sem `auth.external` |

Testes: roundtrip de todos os fixtures; parse tipado de request e response;
desafio external sem `code_verifier`/`device_code`/token; schema recusando
`auth.complete` sem `login_id` ou `callback_url`; `FakeDaemon` com external,
conclusão, `code` repetido, `login_id` desconhecido, callback vazio e negado.

## 11. Fora de escopo

- Loopback HTTP automático. O redirect é externo e a URL é colada; loopback
  fica para quando houver um cliente que possa escutar porta local com
  segurança.
- Deep link por plataforma (`talune://`), `ASWebAuthenticationSession`,
  Custom Tabs e intent Android.
- Refresh e revogação: já cobertos pelo core.
- Múltiplas contas.

## 12. Decisões em aberto

| Tema | Situação | Recomendação |
| --- | --- | --- |
| Redirect externo | o cliente cola a URL final; não há loopback | manter até um cliente com captura nativa; então avaliar `auth.external` com `redirect_uri` próprio |
| Cancelamento no meio do `auth.complete` | a troca segura o gate do manager e não é abortada | aceitar; a troca tem timeout de 30 s e o `login_id` expira em 300 s |
| `auth.login` com pendente de outro fluxo | devolve o mesmo desafio | manter idempotência; cancelar exige `auth.logout` ou `cancel_login` |
| `user_code` vazio no schema | relaxado para todos os fluxos | device valida no core; se um cliente antigo exibir código vazio, é bug do cliente |
| TV sem navegador | device segue para catálogo | playback em TV depende de outro fluxo; registrar quando houver aparelho |

## 13. Critérios de aceite

- [x] `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test` e `cargo test --features fake` verdes.
- [x] `scripts/validate_fixtures.py` valida 120 fixtures.
- [x] `docs/methods.md`, `docs/versioning.md`, `docs/status.md`,
      `docs/README.md` e `CHANGELOG.md` atualizados.
- [x] `PROTOCOL_MINOR` = 7 e crate `0.5.0`.
- [x] Nenhum campo, método ou evento removido.
- [x] Device continua no wire e no `FakeDaemon`.
