# Transporte FFI

Usado por iOS e Android.

- Bindings gerados por UniFFI a partir do adapter de cada app.
- O core não conhece Swift nem Kotlin.
- Chamadas assíncronas rodam no runtime do core.
- Eventos chegam por callback; o app converte para `AsyncStream` ou `Flow`.

## Regras

- Struct de UI não cruza a fronteira.
- Ticket de playback é opaco.
- O adapter nativo resolve o ticket no serviço de mídia.
- Nenhum token ou URL assinada chega à tela.
- Toda chamada devolve erro tipado com código estável.

## Compatibilidade

Bindings e biblioteca precisam da mesma versão. Bump de core exige regerar
bindings e rebuildar o app. Não existe hot swap em mobile.
