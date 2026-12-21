# Deep link `tidal://`

Data: 2026-11-06. Branch `feat/TAURI-SVELTE-janela-personalizada`.

## 1. Objetivo

O Talune abre links `tidal://`. Ao clicar num link desses, o Talune vem para a frente e
navega para a tela de detalhe da entidade. O app oficial do Tidal faz o mesmo com
`setAsDefaultProtocolClient('tidal')` e descarta a query string do link.

## 2. Escopo

Entra:

- registro do esquema `tidal` pelo `tauri-plugin-deep-link`;
- parser puro `rota_do_link` em `src-tauri/src/links.rs`;
- entrega da rota ao frontend por evento, inclusive quando o link abre o app (partida fria);
- `Detail` mostrando o tipo recebido.

Não entra:

- carregar a entidade (`Detail` segue um placeholder, como já era);
- links `https://tidal.com/...` (o plugin só registra esquemas próprios no desktop);
- tocar a faixa ao abrir o link;
- `tidal://search?q=`: a query é descartada, como no app do Tidal.

## 3. Formatos aceitos

`tidal://<tipo>/<id>` e `tidal:///<tipo>/<id>`. Tipos: `track`, `album`, `artist`, `playlist`,
`mix`, `video`, as rotas endereçáveis por id do Tidal (`labs/UI-MOCKS/UI-Official-Tidal-Ref/
navigation.md`, seção 1). O id tem de casar com `[A-Za-z0-9-]{1,64}` (cobre id numérico e
uuid de playlist). Segmentos depois do id e a query são descartados. Qualquer outra coisa
(esquema diferente, tipo fora da lista, id vazio ou com caracteres fora do padrão) é
descartada em silêncio.

Rota resultante: `/detail/<id>?tipo=<tipo>`. A rota `/detail/:id` já existe; o tipo vai na
query para não mudar a tabela de rotas.

## 4. Entrega ao frontend

1. O Rust extrai a rota e a guarda em `LinkPendente` (`Mutex<Option<String>>`).
2. O frontend, ao montar o `App`, assina `talune-link` e emite `talune-pronto`.
3. Ao receber `talune-pronto`, o Rust emite `talune-link` com a rota pendente, se houver.
4. Com o app já pronto, um link novo emite `talune-link` na hora.
5. O `App` repassa a rota para `pedirNavegacao`, o mesmo caminho do menu.

A janela também é trazida para a frente (`reexibir_janela`).

## 5. Segunda instância e partida fria

`tauri-plugin-single-instance` com a feature `deep-link` repassa o link da segunda instância
ao plugin de deep link no Windows e no Linux. No macOS o sistema entrega o link por
`on_open_url`. Na partida fria, `get_current()` devolve o link que abriu o app.

## 6. Efeito colateral

Registrar `tidal://` disputa o esquema com o app oficial do Tidal: quem foi registrado por
último costuma abrir os links. No macOS o registro só vale no app empacotado (vem do
`Info.plist` gerado no bundle); em `tauri dev` o macOS não registra o esquema. No Windows e no
Linux o app chama `register_all` na partida, o que também funciona em desenvolvimento.

## 7. Segurança

O link vem de fora do app. O parser só devolve uma rota montada pelo próprio código, com tipo
da lista fixa e id restrito a `[A-Za-z0-9-]`. O frontend nunca recebe o texto do link.
