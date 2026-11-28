# Transporte FFI

> **Status: histórico.** Esta spec registrava a ponte FFI/UniFFI cogitada em
> 2026-10-31. O ADR 0002 da raiz e o ADR 0004 da raiz substituíram esse caminho:
> o mobile roda a metade Rust do plugin do `talune-client` no processo, com o
> mesmo `talune-engine-dispatch`, e `talune-ffi`/UniFFI não serão criados. O
> conteúdo abaixo fica como registro da paridade de comportamento; as regras de
> auth, erro, capability e segredo continuam válidas.

Esta spec descrevia o transporte FFI para macOS, iOS e Android, inclusive Android
TV. O Windows usa [IPC](transport-ipc.md); o mobile usa hoje o core no processo.
A decisão de contrato único com transporte por plataforma está na ADR 0016 do
core (`talune-core/docs/adr/0016-transport-per-platform.md`).

- `talune-ffi` seria dono dos DTOs Swift e Kotlin e dos bindings UniFFI.
- O protocolo é dono do wire JSON e dos fixtures; a UI não reutiliza o tipo de
  wire.
- O core não conhece Swift nem Kotlin.
- Chamadas assíncronas rodam no runtime do core.
- Eventos chegam por callback; o app converte para `AsyncStream` ou `Flow`.
- A semântica é a mesma do IPC; o wire não muda por causa do transporte.

## Paridade IPC x FFI (histórica)

| Capacidade | IPC (Windows, Linux) | FFI (macOS, iOS, Android) |
| --- | --- | --- |
| `auth.login` | request `auth.login` com `flow` opcional; resposta `AuthChallenge` | `auth_login(flow)` devolve o mesmo desafio |
| `auth.status` | request `auth.status`; resposta `AuthState` | `auth_status()` devolve o mesmo estado |
| `auth.logout` | request `auth.logout`; resposta ok | `auth_logout()` |
| `auth.changed` | evento JSON Lines com `seq` | callback `auth_changed`, convertido em `AsyncStream`/`Flow` |
| `catalog.home` | request/response `CatalogPage` | `catalog_home(params)` |
| `catalog.artist` | request/response `CatalogPage` | `catalog_artist(params)` |
| `catalog.album` | request/response `CatalogPage` | `catalog_album(params)` |
| `catalog.playlist` | request/response `CatalogPage` | `catalog_playlist(params)` |
| `catalog.more` | request/response `CatalogPage` com uma seção | `catalog_more(params)` |
| Erro | `error.code`, `message`, `retryable` | erro tipado com o mesmo código e `retry_after_seconds` quando houver |
| Capabilities | lista no `hello` | lista no `RuntimeInfo` do `init` |
| Imagem | `image_id` + `ImageTemplate` no payload | os mesmos campos no DTO |
| Token | nunca no wire | nunca no DTO |

O polling do device flow é do core nas duas pontes. A UI não chama
`auth.status` em laço; ela observa `auth.changed` e reconcilia com
`auth.status` ao iniciar ou voltar do background.

A paridade é de comportamento e de campos, não de tipo. `talune-ffi` converteria
os payloads do protocolo em DTOs idiomáticos e provaria a conversão com os
mesmos fixtures do IPC (ADR 0002 local, histórico). Nenhum campo, método ou
evento novo nasceria na FFI; mudança de contrato começa no protocolo.

## Device flow e playback

- O device flow é o login de catálogo e de TV. Ele devolve `user_code` e
  `verification_uri`; o app abre a URL ou mostra o código.
- O core faz o polling e grava os tokens no cofre da plataforma. Nenhum token,
  `device_code`, JWT ou URL assinada cruza a FFI.
- A decisão de PKCE (`external`) para playback segue em aberto (C-01). Até prova
  real, device não promete sessão de playback; o fluxo `external` exige revisão
  do protocolo e não é anunciado como capability.
- `auth.cancel` não existe no wire v1.6. Fechar a tela é cancelamento local;
  `auth.logout` cancela o pendente e desloga.

## Regras

- Struct de UI não cruza a fronteira.
- Ticket de playback é opaco.
- O adapter nativo resolve o ticket no serviço de mídia.
- Nenhum token ou URL assinada chega à tela.
- Toda chamada devolve erro tipado com código estável.
- O adapter converte wire em DTO e prova a conversão com os fixtures de
  `talune-protocol`.
- A ordem dos eventos é a ordem das transições do core; evento perdido por
  consumidor lento não muda o estado, que é relido por `auth.status`.

## Compatibilidade

Bindings e biblioteca precisam da mesma versão. Bump de core exige regerar
bindings e rebuildar o app. Não existe hot swap em mobile.

A conformidade entre FFI e IPC é provada nos mesmos fixtures, não por
compartilhar tipos. Ver [ADR 0002](../adr/0002-ffi-type-ownership.md).

O wire continua v1.6. Esta spec não adiciona método, campo ou evento; só fixa a
paridade de transporte. A implementação da ponte está na spec do core
`talune-core/docs/specs/2026-11-01-ffi-runtime-auth.md`.
