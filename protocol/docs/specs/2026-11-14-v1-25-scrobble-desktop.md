# Spec v1.25: scrobble desktop (`pending`, `enabled`)

Data: 2026-11-14. Wire: 1.24 → 1.25. Wire aprovada pelo dono em 2026-11-14.

## Mudança

Aditiva (regra 2 do protocolo): `ScrobbleStatus` ganha `pending?` (u32, itens
na fila) e `enabled?` (bool, opt-in `scrobble.enabled`); `settings.get` /
`settings.set` aceitam `scrobble.enabled` (padrão `false`).

## Fluxo

`scrobble.login` chama `auth.getToken` e devolve `verification_uri` desktop
(`https://www.last.fm/api/auth/?api_key=<key>&token=<request_token>`); o shell
abre a URL no navegador do sistema. `scrobble.complete { login_id }` chama
`auth.getSession` e grava a session key no cofre (`lastfm.session`).
Sem credencial no binário: capability `scrobble` ausente e `scrobble.*`
responde `unsupported_method`.

## Compatibilidade

Engine e cliente v1.24 ignoram os campos novos (R8). Nenhum segredo em
fixture, schema ou doc; `api_sig` nunca sai do Rust.
