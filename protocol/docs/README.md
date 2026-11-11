# Documentação do Protocolo

O contrato é único. Consumidores: `talune-core` (transporte e despacho),
`talune-audio` (servidor do pipe e áudio nativo) e `talune-client` (shell
Svelte 5 + Tauri 2 nos cinco alvos).

- [Arquitetura](architecture.md): envelope, handshake e fronteiras.
- [Rota](route.md).
- [Versionamento](versioning.md): wire, artefato, tags e capabilities.
- [Status](status.md).
- [Roadmap](roadmap.md).
- [Erros](errors.md): códigos estáveis.
- [Métodos](methods.md): comandos e eventos.
- [Wire format](specs/wire-format.md): JSON Lines e limites.
- [Transporte IPC](specs/transport-ipc.md): named pipe no Windows; contrato de Unix socket no Linux.
- [Transporte FFI](specs/transport-ffi.md): histórico da ponte UniFFI, não criada; o mobile usa o core no processo.
- [ADR 0001](adr/0001-json-lines-envelope.md): envelope.
- [ADR 0002](adr/0002-ffi-type-ownership.md): dono dos tipos FFI (histórico, substituído).
- [Implementação v1.4](specs/2026-10-31-protocol-v1.4-implementation.md): o que foi feito e pendências.
- [Spec de auth por device flow (v1.5)](specs/2026-10-31-auth-device-flow.md): contrato histórico.
- [Spec de descoberta de catálogo sem login (v1.6)](specs/2026-10-31-catalog-browse.md): home, artista, álbum, playlist e paginação.
- [Spec de login externo PKCE (v1.7)](specs/2026-11-01-auth-external.md): `auth.external`, `auth.complete` e colagem da URL final.
- [Spec de origem da fila, tier de qualidade e volume forçado (v1.11)](specs/2026-11-02-playback-source-quality.md): `source`, `quality_tier`, `quality_label` e `volume.set { force }`.
- [Spec de troca de qualidade ao vivo (v1.12)](specs/2026-11-02-quality-set.md): `quality.set`.
- [Spec de profile do usuário no login (v1.14)](specs/2026-11-06-auth-user-profile.md): `AuthState.profile?` com `UserProfile` tudo opcional, sem mudar o fluxo de auth.
- [Spec da faixa salva no status (v1.23)](specs/2026-11-11-v1-23.md): `saved?` em `track.started` e no `status`, do espelho local, sem método novo.
- [Spec de mixes e rádios (v1.21)](specs/2026-11-09-v1-21.md): `collection.mixes`, `limit`/`cursor` opcionais e capability `collection.mixes`, sem rádio inventado.
- [Spec do Feed de novidades (v1.22)](specs/2026-11-10-v1-22.md): `collection.feed`, `limit` opcional, selo de visto e total de não vistos, só para quem o usuário segue.
- [Skills](skills.md).
