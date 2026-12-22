# Barra e rail — o que falta fora do cliente

Data: 2026-11-06. Origem: branch `fix/TAURI-SVELTE-barra-mocks`.

Este documento não define wire. Ele lista o que a barra e o rail dos mocks de
`labs/UI-MOCKS/variante-d-sintese` exigem e que hoje não chega ao WebView, com o
dono de cada frente. Nenhum nome de método, campo ou payload aqui é contrato:
quem decide a forma é o `talune-protocol`; quem implementa é `talune-core`.

## 1. Já fiado (não reabrir)

| Capacidade | Onde nasce |
| --- | --- |
| Repetição (`Off`/`All`/`One`) | `repeat.set` no protocolo, despacho e player; `commands::repeat_set` no shell |
| Selo formatado (`16-BIT 44.1KHZ`) | `status.quality_label` |
| Faixa (`lossy`/`lossless`/`hi_res`) do selo | `status.quality_tier`, hoje exposto em `QueueStatus.qualityTier` |
| Fila e embaralhamento | `queue.get`, `queue.shuffle`, `queue.unshuffle` |
| Dispositivos (listar e escolher) | `devices.list`, `device.select` já no IPC do shell |

## 2. Letra — precisa do core e do shell

O mock `player-bar.html` tem o botão de letra na zona direita. O core já
responde `lyrics`, mas devolve o payload cru do provedor (texto, fonte,
sincronia, campos de terceiro). O contrato v1.13 registra que `track` e `lyrics`
crus não sobem ao WebView sem DTO mínimo.

Pedido:

1. `talune-protocol`: definir a forma mínima e estável de letra para a barra
   (linhas, tempo de cada linha quando existir, se há sincronia, origem). Sem
   texto cru de provedor e sem campo que só o provedor entende.
2. `talune-core`: mapear o payload do provedor para essa forma, com ausência
   explícita quando não houver letra.
3. `talune-client`: comando no shell (`COMMANDS`, `build.rs`, capability,
   wrapper, DTO), assinatura de evento se a letra mudar por faixa, e só então
   o painel de letra.

Enquanto isso o botão fica desabilitado com motivo, sem `onclick` vazio
disfarçado de recurso.

## 3. Fila — precisa de metadado no core

`queue.get` devolve `trackIds`, `index`, `shuffled` e `sourceTitle`. O mock
`fila.html` mostra título, artista e duração por linha.

Pedido:

1. `talune-protocol`/`talune-core`: decidir se `queue.get` passa a carregar
   metadado mínimo por item ou se existe uma leitura própria da fila. A decisão
   é do contrato, não do cliente.
2. `talune-core`: preencher o metadado sem quebrar cliente antigo.
3. `talune-client`: painel de fila do mock, depois do contrato.

## 4. Bit-perfect — já está no `status`, falta expor

`status.bit_perfect` existe no protocolo e é descartado no DTO do shell (há
teste garantindo que não vaza como camelCase). O mock mostra o selo invertido
ao lado do selo de qualidade.

Pedido: o shell passa a expor o booleano no `QueueStatus` (ou o core passa a
resolver a combinação com `exclusive.set`), o cliente pinta a variante.

## 5. Rail — contadores e playlists

O mock `rail.html` mostra contagem por item de coleção e três playlists.
`library.stats` já é despachado no core. Falta comando no shell e DTO.
Playlists exigem contrato próprio (o core não tem leitura de playlist de
usuário nesta versão).

Pedido: shell para `library.stats` e contrato de playlist antes de desenhar as
linhas do mock.

## 6. Metadado de faixa na barra

O mock tem título, linha `artista · álbum` e origem. Hoje a barra mostra o
`trackId` e o `sourceTitle`. Título e artista não estão no `status`.

Pedido: a ponte contínua de eventos (`track.started`) ou metadado no `status`,
com DTO mínimo no shell. Até lá a barra não inventa texto.

## 7. Design — breakpoint da barra

O mock esconde volume e selo abaixo de 68rem de largura da barra. O cliente não
escreve `rem` literal em `<style>` (`talune-css`), então falta um token de
breakpoint do `talune-design` para a barra compacta.

Pedido: token de largura da barra compacta; aí o `@container` entra com o nome
`tocador`, que já existe no componente.
