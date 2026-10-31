# Transporte FFI

Usado por macOS, iOS e Android.

- `talune-ffi` é dono dos DTOs Swift e Kotlin e dos bindings UniFFI.
- O protocolo é dono do wire JSON e dos fixtures; a UI não reutiliza o tipo de
  wire.
- O core não conhece Swift nem Kotlin.
- Chamadas assíncronas rodam no runtime do core.
- Eventos chegam por callback; o app converte para `AsyncStream` ou `Flow`.

## Regras

- Struct de UI não cruza a fronteira.
- Ticket de playback é opaco.
- O adapter nativo resolve o ticket no serviço de mídia.
- Nenhum token ou URL assinada chega à tela.
- Toda chamada devolve erro tipado com código estável.
- O adapter converte wire em DTO e prova a conversão com os fixtures de
  `talune-protocol`.

## Compatibilidade

Bindings e biblioteca precisam da mesma versão. Bump de core exige regerar
bindings e rebuildar o app. Não existe hot swap em mobile.

A conformidade entre FFI e IPC é provada nos mesmos fixtures, não por
compartilhar tipos. Ver [ADR 0002](../adr/0002-ffi-type-ownership.md).
