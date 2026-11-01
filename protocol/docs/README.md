# Documentação do Protocolo

- [Arquitetura](architecture.md): envelope, handshake e fronteiras.
- [Rota](route.md).
- [Versionamento](versioning.md): major, minor e capabilities.
- [Status](status.md).
- [Roadmap](roadmap.md).
- [Erros](errors.md): códigos estáveis.
- [Métodos](methods.md): comandos e eventos.
- [Wire format](specs/wire-format.md): JSON Lines e limites.
- [Transporte IPC](specs/transport-ipc.md): named pipe (Windows) e Unix socket (Linux).
- [Transporte FFI](specs/transport-ffi.md): macOS, iOS e Android.
- [ADR 0001](adr/0001-json-lines-envelope.md): envelope.
- [ADR 0002](adr/0002-ffi-type-ownership.md): dono dos tipos FFI.
- [Implementação v1.4](specs/2026-10-31-protocol-v1.4-implementation.md): o que foi feito e pendências.
- [Spec de auth por device flow (v1.5)](specs/2026-10-31-auth-device-flow.md): rascunho.
- [Spec de descoberta de catálogo sem login (v1.6)](specs/2026-10-31-catalog-browse.md): home, artista, álbum, playlist e paginação.
- [Spec de login externo PKCE (v1.7)](specs/2026-11-01-auth-external.md): `auth.external`, `auth.complete` e colagem da URL final.
- [Skills](skills.md).
