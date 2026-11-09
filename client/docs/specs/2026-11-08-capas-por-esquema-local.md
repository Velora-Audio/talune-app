# Spec: capas por esquema local e capa animada do álbum

Data: 2026-11-08. Repo: `talune-client`. Status: implementado, sem validação com
rede real nem com o app rodando.

Consome o contrato 1.18 (`image.get`, `video.get`, `CatalogItem.video_cover_id`,
`settings.get`/`settings.set` de `cover.quality` e `cover.animated`). Desenho do
core em `talune-core/docs/specs/2026-11-08-media-content.md` (§5 e §13.3) e do
contrato em `talune-protocol/docs/specs/2026-11-08-v1-18-image-get.md`.

## Objetivo

1. A UI mostra capa sem receber URL do TIDAL, token ou URL assinada: ela só
   conhece `image_id` e um lado da escada; os bytes vêm do core.
2. O álbum anima a capa quando o catálogo traz `video_cover_id`, o interruptor
   está ligado e o sistema não pede movimento reduzido.
3. Qualidade e interruptor da capa animada ficam em Configurações e vivem no
   core (R3); a UI só lê e escreve.

## Esquema de URI local `talune-cover`

O WebView não abre rede (CSP) e o shell não devolve caminho de arquivo. O shell
registra um esquema de URI customizado do Tauri 2 com
`register_asynchronous_uri_scheme_protocol("talune-cover", ...)`.

Origem do esquema, como o Tauri 2 expõe (com `useHttpsScheme: false`):

| Alvo | Origem |
| --- | --- |
| Windows e Android | `http://talune-cover.localhost` |
| macOS, iOS e Linux | `talune-cover://localhost` |

A UI monta a URL com `convertFileSrc(caminho, 'talune-cover')` do
`@tauri-apps/api`, que escolhe a origem certa; o `caminho` vai codificado em um
único segmento.

Caminhos (antes da codificação):

| Recurso | Caminho | Método do wire |
| --- | --- | --- |
| Capa | `image/{size}/{image_id}` | `image.get { image_id, size }` |
| Capa animada | `video/{video_id}` | `video.get { video_id }` |

Regras do handler (nada de URL externa):

- Só `GET` e `HEAD`. Outro método responde 405. Query string responde 400.
- `image_id` precisa ser UUID de molde (`image_limits::is_template_id`) ou
  ticket (`image_limits::is_ticket`); `size` precisa estar em
  `image_limits::SIZES`; `video_id` precisa passar `video_limits::is_video_id`.
  Qualquer outra coisa responde 400 sem chamar o engine. As funções vêm do
  `talune-protocol`; o shell não copia a regra.
- `Content-Type` só sai de lista fechada (`image/jpeg`, `image/png`,
  `image/webp`, `image/avif`, `image/gif`, `video/mp4`) e precisa bater com o
  recurso pedido; o resto responde 502.
- Vídeo aceita `Range` de um intervalo (`206` com `Content-Range` e
  `Accept-Ranges: bytes`), porque o WebView pede faixas para `loop` e `seek`.
  Intervalo fora do corpo responde 416.
- Erros do engine viram status sem corpo: `invalid_request` 400, `not_found`
  404 (inclui `ticket_expired`), `rate_limited` 429, `engine_timeout` 504,
  `engine_unavailable` 503, o resto 502. Nenhuma mensagem do engine é copiada.
- No modo fake (`TALUNE_FAKE=1`) a capa é um PNG sintético de 1 pixel e o vídeo
  responde 404.

## CSP

Só o esquema local entra; nada de host do TIDAL, `https:`, wildcard, `blob:`
ou `data:` novo.

```text
img-src   'self' data: talune-cover://localhost http://talune-cover.localhost
media-src talune-cover://localhost http://talune-cover.localhost
```

## Comandos Tauri (lista fechada e capability)

Quatro comandos, cada um 1:1 com um método do wire, chave fixa vinda de
`cover_settings` do protocolo, DTO sem segredo. O shell não combina chamadas e
não valida valor de domínio; o core valida.

| Comando | Wire | DTO |
| --- | --- | --- |
| `cover_quality_get` | `settings.get { key: cover.quality }` | `{ quality }` |
| `cover_quality_set(quality)` | `settings.set { key: cover.quality, value }` | `{ quality }` |
| `cover_animated_get` | `settings.get { key: cover.animated }` | `{ animated }` |
| `cover_animated_set(animated)` | `settings.set { key: cover.animated, value }` | `{ animated }` |

Cada um entra em `src-tauri/commands.rs`, em `src-tauri/build.rs` (via a lista)
e como `allow-*` em `capabilities/main.json`.

`image.get` e `video.get` não são comandos: os bytes passam só pelo esquema.

## Composition root

`Dispatcher::with_images(<cache>/covers)` liga `image.get` e `video.get`
(o vídeo cai em `covers/video`); `Dispatcher::with_settings(<dados>/settings.sqlite)`
liga as preferências. Preferência é por dispositivo, não por usuário, por isso
um `settings.sqlite` próprio e não a biblioteca por conta.

| Alvo | Cache de capas | Preferências |
| --- | --- | --- |
| Windows | `%LOCALAPPDATA%\Talune\cache\covers` | `%LOCALAPPDATA%\Talune\settings.sqlite` |
| macOS | `~/Library/Caches/Talune/covers` | `~/Library/Application Support/Talune/settings.sqlite` |

Sem a variável de ambiente do sistema o root não liga o serviço e o método
responde `unsupported_method`, sem quebrar o resto.

## UI

- `urlDaCapa(template, imagemId, tamanho)` mantém a assinatura. O `template` só
  fornece a escada de tamanhos (menor degrau que cobre o pedido, senão o maior);
  o campo `url` do molde não é lido. `urlDoVideoDaCapa(videoCoverId)` monta a URL
  do vídeo.
- Capa que falha ao carregar (ticket vencido, 404): a imagem some e a UI pede
  recarga do dado da página uma única vez por página (`recargaDeCapas`),
  reabilitada quando o usuário navega. Sem laço.
- Álbum: `CabecalhoAlbum` sobrepõe `<video autoplay muted loop playsinline
  preload="metadata" poster={capa estática}>` à imagem. O vídeo só monta com
  `video_cover_id`, interruptor ligado e `prefers-reduced-motion:
  no-preference`. `IntersectionObserver` e `visibilitychange` pausam o clipe
  fora da tela ou da aba; `error` volta à imagem estática sem mensagem. O mini
  player não anima.
- Configurações: seção "Capas animadas" com interruptor e quatro qualidades
  (Econômica ~240 KB, Padrão ~540 KB, Alta ~700 KB, Máxima ~1,9 MB, como texto
  estimado). Sem resposta do core (`null`), os controles ficam desabilitados
  (R8). Padrão do produto: Padrão (640 px) e interruptor ligado.

## Testes

Handler: análise de caminho, validação, erros por status, `Content-Type`,
`Range`, decodificação de base64 e fake. IPC: `capas.test.ts`,
`boundary.test.ts` (DTO sem URL), wrappers dos comandos. UI: componentes de
capa, `CabecalhoAlbum`, seção de Configurações e `settings.test.ts`.

## Fora do que foi verificado

Rede real, payload real de `videoCover`, reprodução do `<video>` no WebView2 e
no WKWebView, comportamento de `Range` no handler com o WebView real e o app em
execução.
