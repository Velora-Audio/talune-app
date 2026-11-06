# Spec — profile do usuário no contrato (wire v1.14)

Wire atual: 1.13 (`PROTOCOL_MINOR = 13`). Wire proposta: 1.14, aditiva.
Crate: `0.11.0` hoje, `0.12.0` nesta fatia. Tag `v1.14.0` só o dono cria.
Fluxo de auth (device/external, `LoginManager`, refresh, dispatch
`auth.status/login/complete/logout`) não muda: só adição.

## Motivação

Ao logar, o cliente precisa mostrar quem está logado (nome no `ContaNav`)
sem inferir campo na UI (R2 do ADR 0005) e sem simular ausência (R8).
Hoje `AuthState` só carrega `logged_in`, `tier?`, `expires_at?`,
`country?` e `pending?`: nenhum dado do usuário. O core já resolve o
perfil via `GET users/me` (fatia P2); o contrato precisa transportá-lo.

## Campo

`AuthState` ganha `profile?` (`UserProfile`, tudo opcional, `serde`
`default` + `skip_serializing_if`):

- `username?`, `first_name?`, `last_name?`, `display_name?` (derivado no
  core: `firstName + lastName`, senão `username`, senão ausente),
- `email?`, `email_verified?` (cruzam o wire por decisão do dono; a UI
  não lê nem exibe email nesta fatia),
- `artist_id?` (relação de artista, sem avatar: sem fonte de avatar, a
  UI usa a inicial de `display_name` como formatação visual).

Fora de escopo: id numérico interno, tokens, avatar remoto, plano.

## Gate

Cliente só lê `profile` com `hello.protocol.minor >= 14`. Servidor
v1.13 ou anterior nunca envia o campo; cliente v1.13 ignora o campo
novo por regra (campo desconhecido é ignorado). `email` pode ser
cortado antes da tag se PII no WebView incomodar (pergunta aberta).

## Fixtures (fictícios, nunca dado real)

- `fixtures/responses/auth.status.json`: logado com profile completo
  (`ouvinte42` / `Ouvinte Silva`).
- `fixtures/responses/auth.complete.json`: idem.
- `fixtures/events/auth.changed.logged_in.json`: `state: logged_in`
  com `auth.profile` completo.
- `FakeDaemon`: `auth_state()` devolve profile completo logado,
  ausente deslogado; `auth.changed` acompanha.
- Roundtrip: ausente (`{"logged_in": false}`), parcial (só
  `username`), completo (fixture). Legado sem `profile` parseia com
  `profile: None`.

## Compatibilidade

Aditivo puro: nenhum método, evento, capability ou semântica muda.
`userProfile` no schema aceita `string|null` por campo, sem `minLength`
restritivo. Testes antigos passam sem alteração (só o trava-versão
`protocol_version_is_1_14` acompanha o bump).
