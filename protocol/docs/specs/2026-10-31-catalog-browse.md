# Spec: descoberta de catálogo sem login (v1.6)

Data: 2026-10-31. Status: contrato implementado no protocolo; core implementado.
A camada de engine citada abaixo foi escrita no então `talune-windows`; na
topologia de 2026-11-04, o despacho vai para
`talune-core/crates/talune-engine-dispatch` e o root para `talune-client`. Base:
`feat/protocol-v1.5-auth` `ccf1d05`.
Branch: `feat/protocol-v1.6-catalog`. Mudança aditiva; não quebra v1.0–v1.5.

## 1. Objetivo

Permitir que o cliente único, nos cinco alvos (Windows 11, macOS 13+, Android,
iOS 16.4+ e Android TV), abra com a interface do catálogo mesmo sem sessão:
artistas populares, descoberta e navegação até artista, álbum e playlist. O
contrato descreve só o que cruza a fronteira. Credencial de serviço, fonte dos
dados e política de cache são do core.

Hoje a v1.5 só entrega busca, sugestão e faixa, e a spec do v1.5 manda todo
método de catálogo sem sessão para `unauthorized`. O cliente deslogado não tem
tela para mostrar.

## 2. Decisões

| Decisão | Escolha | Motivo |
| --- | --- | --- |
| Forma da tela | página com seções ordenadas: `CatalogPage` com `CatalogSection` | home, artista, álbum e playlist usam o mesmo tipo; o serviço também modela páginas como módulos ordenados (E2, E5) |
| Itens | um tipo `CatalogItem`, polimórfico por `type` string | busca, home e detalhe compartilham o mesmo cartão; sem tipo por entidade |
| Métodos | `catalog.home`, `catalog.artist`, `catalog.album`, `catalog.playlist`, `catalog.more` | menor conjunto que sustenta a home e a navegação para os três detalhes, mais paginação |
| Paginação | cursor opaco por seção, continuado por `catalog.more` | o serviço pagina por cursor (E4); o cursor carrega todo o contexto, então o cliente não repete parâmetros |
| Resultado | os cinco métodos devolvem `CatalogPage`; `catalog.more` devolve página com uma só seção | um parser no cliente |
| Imagem | `image_id` opaco no item e `ImageTemplate` na página | seção 4 |
| Sem login | capabilities `catalog.browse` e `catalog.guest`, mais `audience` no resultado e `requires_session` na seção | seção 5 |
| `client_credentials` | detalhe do core; não existe no wire | regra do v1.5 |
| Título | campo único `title`, inclusive para artista | evita `name` e `title` na mesma estrutura |
| Valor extensível | string, nunca enum fechado | regra 4 do `AGENTS.md` |

## 3. Superfície nova

### 3.1 Métodos

| Método | Params | Resultado |
| --- | --- | --- |
| `catalog.home` | `limit`, `country`, `locale`, `seed`, todos opcionais | `CatalogPage` sem `item` |
| `catalog.artist` | `id`, `limit`, `country`, `locale` | `CatalogPage` com `item` do tipo `artist` |
| `catalog.album` | `id`, `limit`, `country`, `locale` | `CatalogPage` com `item` do tipo `album` |
| `catalog.playlist` | `id`, `limit`, `country`, `locale` | `CatalogPage` com `item` do tipo `playlist` |
| `catalog.more` | `cursor`, `limit` | `CatalogPage` com uma seção |

Params:

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `id` | string não vazia | sim nos três detalhes | opaca para o cliente; vem de `CatalogItem.id` |
| `cursor` | string de 1 a 2048 caracteres | sim em `catalog.more` | vem de `CatalogSection.next_cursor`; o cliente nunca interpreta |
| `limit` | inteiro de 1 a 100 | não | teto de itens por seção; padrão 20 em home e detalhe, 50 em `catalog.more` |
| `country` | string ISO 3166-1 alfa-2 | não | padrão: país da sessão, senão o do core |
| `locale` | string BCP 47 | não | idioma dos textos; padrão do core |
| `seed` | string opaca | não | devolvida em `CatalogPage.seed`; reenviada mantém a ordem estável |

`catalog.home` aceita `params` ausente ou `{}`.

### 3.2 `CatalogPage`

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `sections` | `CatalogSection[]` | sim | ordem do servidor; o cliente preserva |
| `item` | `CatalogItem` | não | assunto da página; ausente em `catalog.home` e `catalog.more` |
| `audience` | string | não | `guest` ou `user`: variante servida |
| `country` | string | não | país efetivamente usado |
| `locale` | string | não | idioma efetivamente usado |
| `seed` | string | não | semente da ordenação; reenviar em `catalog.home` |
| `ttl_seconds` | inteiro | não | validade sugerida; `0` significa não guardar |
| `images` | `ImageTemplate` | não | obrigatório na prática quando algum item tem `image_id` |

### 3.3 `CatalogSection`

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `id` | string | sim | estável dentro da resposta; `catalog.more` devolve o mesmo `id` da origem |
| `kind` | string | sim | intenção do conteúdo; seção 3.5 |
| `title` | string | sim | já localizado conforme `locale` |
| `items` | `CatalogItem[]` | sim | vazio quando `requires_session` é verdadeiro |
| `subtitle` | string | não | |
| `layout` | string | não | `grid`, `list` ou `shortcut`; sugestão de apresentação |
| `next_cursor` | string | não | presente se há mais itens |
| `total` | inteiro | não | total conhecido da seção |
| `requires_session` | booleano | não | verdadeiro: seção existe, mas exige sessão |

### 3.4 `CatalogItem`

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `type` | string | sim | `artist`, `album`, `playlist`, `track`; outros valores são válidos |
| `id` | string | sim | em `track` é o inteiro decimal usado por `play`, `queue.set` e `status` |
| `title` | string | sim | nome do artista, título do álbum, da faixa ou da playlist |
| `subtitle` | string | não | artista da faixa e do álbum, dono da playlist |
| `image_id` | string | não | referência opaca de imagem quadrada |
| `duration_ms` | inteiro | não | faixa, álbum, playlist |
| `explicit` | booleano | não | selo de conteúdo explícito |
| `available` | booleano | não | `false`: existe, mas não toca neste país ou conta; ausente significa `true` |
| `quality` | `Quality` | não | melhor qualidade anunciada; reutiliza o tipo existente |
| `subtype` | string | não | álbum: `album`, `ep`, `single`, `compilation`; playlist: `editorial`, `user`, `mix`, `artist` |
| `release_date` | string `AAAA-MM-DD` | não | álbum |
| `item_count` | inteiro | não | faixas do álbum ou da playlist |
| `track_number` | inteiro | não | posição na faixa dentro do volume |
| `volume_number` | inteiro | não | disco do álbum |
| `artist_id` | string | não | para "Ir para o artista" |
| `album_id` | string | não | para "Ir para o álbum" |
| `followers` | inteiro | não | artista |
| `description` | string | não | só em `CatalogPage.item`; texto puro, sem marcação |

Cliente ignora `type` desconhecido: não mostra ação de abrir e mantém o cartão se
conseguir desenhá-lo com `title`, `subtitle` e `image_id`. Cliente ignora
`kind`, `layout`, `subtype` e `audience` desconhecidos e trata como seção em grade
genérica.

### 3.5 Vocabulário inicial

| Campo | Valores | Contexto |
| --- | --- | --- |
| `type` | `artist`, `album`, `playlist`, `track` | todos |
| `kind` | `popular_artists`, `featured_albums`, `featured_playlists`, `new_releases` | home |
| `kind` | `top_tracks`, `albums`, `singles`, `compilations`, `similar_artists` | artista |
| `kind` | `tracks` | álbum, playlist |
| `kind` | `top_hits`, `artists`, `albums`, `tracks`, `playlists` | busca |
| `kind` | `generic` | qualquer seção sem classificação |
| `layout` | `grid`, `list`, `shortcut` | qualquer |
| `audience` | `guest`, `user` | página |

### 3.6 `ImageTemplate`

| Campo | Tipo | Obrigatório | Nota |
| --- | --- | --- | --- |
| `url` | string | sim | `https`, com `{id}` e `{size}`, sem usuário, query ou fragmento |
| `sizes` | inteiro[] | sim | arestas quadradas suportadas, em pixels, em ordem crescente |

### 3.7 Capabilities

| Capability | Significado |
| --- | --- |
| `catalog.browse` | o servidor implementa os cinco métodos `catalog.*` |
| `catalog.guest` | `catalog.*`, `search`, `suggest` e `track` respondem sem sessão |

`catalog` já existia (v1.0) e continua anunciada. `catalog.guest` não cobre
`play`, `lyrics`, biblioteca nem `queue.*`: continuam `unauthorized` sem sessão.

### 3.8 Busca

`search` ganha o campo opcional `sections` no resultado, com `CatalogSection[]`
(`top_hits`, `artists`, `albums`, `tracks`, `playlists`). `query` e `total`
continuam. `suggest` e `track` não mudam. `track` devolve `id` inteiro e não é
`CatalogItem`; ver decisão em aberto 4.

## 4. Imagem

Decisão: `image_id` opaco por item e `ImageTemplate` por página. Não existe URL
pronta no item.

Motivos:

1. O tamanho depende da tela (dp, escala, TV). URL pronta fixa um tamanho ou
   multiplica URLs por item; uma home com dezenas de cartões repete o mesmo prefixo
   em cada um.
2. O servidor pode trocar de CDN sem mudar o contrato: o template viaja na
   resposta, o contrato não tem host fixo.
3. A URL de imagem do serviço é pública e não assinada (E11): caminho derivado do
   identificador, sem query, baixada sem cabeçalho de autorização. Por isso pode
   cruzar a fronteira. Mesmo assim o schema recusa template com `?`, `#` ou `@`,
   para que token em URL nunca passe.
4. O cliente baixa a imagem pela pilha da plataforma (cache, decodificação, placeholder).
   O core não transporta bytes.

Regras:

- O cliente troca `{id}` por `image_id` e `{size}` por um valor de `sizes`; escolhe o
  menor tamanho maior ou igual ao necessário, e o maior se nenhum bastar.
- `image_id` é opaco. O core decide o formato. Para o TIDAL, o core troca `-` por
  `/` no UUID do serviço, de modo que o template público fica
  `https://<cdn>/images/{id}/{size}x{size}.jpg` (E11). Isso é detalhe do core.
- Item sem `image_id` mostra o placeholder da plataforma.
- `image_id` nunca é URL. O cliente que receber algo com `://` em `image_id`
  trata como ausente.
- Só imagem quadrada nesta fatia. Banner e imagem em outra proporção entram em
  minor futuro como campo opcional novo.

## 5. Acesso sem login

### 5.1 Como o servidor declara

1. Capability `catalog.browse`: os métodos existem.
2. Capability `catalog.guest`: funcionam sem sessão. Sem ela, os métodos exigem
   sessão e respondem `unauthorized` quando deslogado.
3. `CatalogPage.audience`: `guest` quando a resposta foi servida sem sessão,
   `user` com sessão. O cliente usa o campo para decidir se mostra o convite de login.
4. `CatalogSection.requires_session`: a seção existe no desenho da página, mas
   o conteúdo é pessoal. `items` vem vazio. O cliente mostra o convite de login no
   lugar. O servidor pode omitir a seção em vez de sinalizá-la; as duas formas são válidas.

`client_credentials` é do core e não aparece em nenhum desses campos.

### 5.2 Erros

Nenhum código novo.

| Situação | Código | Retry |
| --- | --- | --- |
| método `catalog.*` sem sessão e sem `catalog.guest` | `unauthorized` | sim, após login |
| detalhe pessoal (playlist de usuário, mix) sem sessão | `unauthorized` | sim, após login |
| cursor de seção pessoal depois do logout | `unauthorized` | sim, após login |
| `play` sem sessão | `unauthorized` | sim, após login |
| entidade inexistente, removida ou bloqueada na região | `not_found` | não |
| `cursor` desconhecido, expirado ou corrompido | `invalid_request` | não; o cliente recarrega a página de origem |
| `limit` fora de 1 a 100, `id` vazio, `cursor` ausente | `invalid_request` | não |
| limite do serviço | `rate_limited` | sim, com backoff |
| falha de rede ou do serviço | `internal` | sim |
| servidor v1.5 ou anterior | `unsupported_method` | não |

`rate_limited` pode trazer `details.retry_after_seconds` (inteiro). Sem o campo, o
cliente espera 1 s e dobra até 30 s. O core absorve limites curtos antes de
devolver o erro.

### 5.3 Degradação no cliente

| Estado | Comportamento |
| --- | --- |
| hello sem `catalog.browse` | esconde Home, artista, álbum e playlist; mantém a tela da v1.5 |
| `catalog.browse`, sem `catalog.guest`, deslogado | mostra tela de login; não chama `catalog.*` |
| `catalog.browse` e `catalog.guest`, deslogado | chama `catalog.home` direto; mostra "Entrar" no topo; tocar uma faixa devolve `unauthorized` e abre o login |
| `auth.changed` com `logged_in` ou `logged_out` | descarta `seed` e cursores e recarrega a home |
| `unauthorized` em uma chamada com capability | mantém as outras seções e mostra o convite de login naquela |
| `unsupported_method` | mostra engine desatualizado, como no v1.5 |
| `rate_limited` | mantém o conteúdo atual e tenta de novo com backoff |

## 6. Paginação, ordem e validade

- Cada seção devolve até `limit` itens. Se há mais, `next_cursor` está presente.
- `catalog.more` com o cursor devolve a continuação na seção de mesmo `id`. O cliente
  acrescenta os itens ao fim da seção.
- A ordem de seções e de itens é a do servidor e é estável para o mesmo `seed` e
  o mesmo cursor. Sem `seed`, a ordem pode variar entre chamadas; com ele, o core
  mantém a ordem durante a sessão do cliente (E6).
- O core remove duplicatas de uma mesma seção; o serviço lista a mesma edição
  mais de uma vez (E20). Álbuns, EPs e singles chegam do mais novo para o mais antigo.
- O cursor é válido durante a conexão e até `ttl_seconds` quando informado. O cliente
  não o guarda entre sessões do app.
- `ttl_seconds` é sugestão. Sem o campo, o cliente recarrega ao navegar. Com `0`, não
  guarda a página.
- O frame máximo continua 8 MiB; página nenhuma deve chegar perto disso com `limit` 100.
- O cliente nunca assume que `items.len() == limit` significa fim ou continuação:
  só `next_cursor` decide.

## 7. Comportamento por método

1. `catalog.home` deslogado devolve ao menos uma seção `popular_artists`. Ausência
   é degradação do core; o cliente apenas não desenha a seção. Logado, devolve
   também as seções pessoais.
2. `catalog.artist`: `item` (`type: artist`, com `followers` e `description` quando
   existem) e seções `top_tracks`, `albums`, `singles`, `compilations`,
   `similar_artists`, nessa ordem, omitindo as vazias.
3. `catalog.album`: `item` (`type: album`) e uma seção `tracks` em ordem de
   volume e faixa, com `track_number` e `volume_number`.
4. `catalog.playlist`: `item` (`type: playlist`) e uma seção `tracks`.
5. Faixas indisponíveis vêm com `available: false`; o cliente as mostra
   esmaecidas.
6. `catalog.more` nunca devolve `item`.

## 8. Paridade entre transportes

| Aspecto | Daemon com IPC (Windows) | Core no processo (macOS, iOS, Android, TV) |
| --- | --- | --- |
| Chamada | request/response JSON no named pipe | `dispatch(&Request)` com o mesmo método e params |
| Erro | `error.code` estável | mesmo código no resultado do despacho |
| Capabilities | lista no hello | lista na inicialização do core |
| Imagem | cliente baixa pela URL do template | cliente baixa pela URL do template |
| Evento novo | nenhum | nenhum |

A semântica e a ordem de campos são idênticas. A conformidade é provada pelos
mesmos fixtures, não por tipo compartilhado. O despacho converte
`CatalogItem.type`, `kind` e `layout` em código string com caso desconhecido; o
root não mapeia método (ADR 0004 da raiz).

## 9. Compatibilidade

- Servidor v1.6 com cliente v1.5: o cliente ignora as capabilities novas, nunca chama
  `catalog.*` e continua com busca e auth. O campo `sections` em `search` é ignorado.
- Cliente v1.6 com servidor v1.5: o hello não traz `catalog.browse`; o cliente cai
  no comportamento da v1.5. Se chamar mesmo assim, recebe `unsupported_method`.
- Servidor v1.6 sem `catalog.guest`: o cliente trata como a linha 2 da tabela 5.3.
- Fixtures v1.0–v1.5 continuam válidos.

## 10. Evidências

Cada fato aponta a fonte. "Observado" é o que o artefato mostra; "inferência" é o
que esta spec deduz. As evidências externas vêm do OAS do serviço, de telas do
serviço e de cliente de referência externo; nada foi copiado.

| Id | Fato | Tipo | Fonte | Confiança |
| --- | --- | --- | --- | --- |
| E1 | `GET /dynamicPages` aceita `Client_Credentials` ou PKCE com `r_usr` | observado | OAS do serviço, `paths./dynamicPages.get.security` | alta |
| E2 | `pageType` inclui `HOME_STATIC`, `HOME_EDITORIAL`, `HOME_FREE`, `ARTIST`, `ALBUM`, `PLAYLIST`; `HOME_FREE` não tem `subject` | observado | OAS, parâmetro `filter[pageType]` e `filter[subject]` | alta |
| E3 | `searchResults`, `searchSuggestions`, `artists/{id}`, `albums/{id}`, `playlists/{id}`, `tracks/{id}` e as relações `albums`, `tracks`, `similarArtists`, `items` aceitam `Client_Credentials` | observado | OAS, `security` de cada operação | alta |
| E4 | paginação por `page[cursor]`; `links.next` e `meta.nextCursor`; nenhuma operação de relação expõe tamanho de página | observado | OAS, `Links`, `Links_Meta` e parâmetros | alta |
| E5 | módulo tem `title`, `subtitle`, `previewLayout` (`GRID`, `LIST`, `SHORTCUT`, `UNKNOWN`) e o cliente preserva a ordem do servidor e é dono da geometria | observado | OAS, `DynamicModules_Attributes` | alta |
| E6 | `refreshSeed` mantém resultados de página consistentes numa sessão de cliente | observado | OAS, parâmetro `refreshSeed` | alta |
| E7 | `locale` BCP 47 (padrão `en-US`); `countryCode` ISO 3166-1 alfa-2 opcional | observado | OAS | alta |
| E8 | `dynamicPages` exige `clientVersion`, `deviceType`, `systemType`; o core os fornece | observado | OAS | alta |
| E9 | atributos disponíveis: artista (`name`, `popularity`, `numberOfFollowers`), álbum (`albumType` `ALBUM`/`EP`/`SINGLE`, `explicit`, `numberOfItems`, `releaseDate`, `duration`, `mediaTags`), faixa (`duration`, `explicit`, `availability`), playlist (`playlistType`, `numberOfItems`, `description`) | observado | OAS, `*_Attributes` | alta |
| E10 | a home de referência monta fileiras de playlists e mixes (`PLAYLIST_LIST`, `MIX_LIST`) com token de usuário | observado | cliente de referência externo, home autenticada | alta com usuário; não verificado sem sessão |
| E11 | URL de capa: `…/images/{UUID com / no lugar de -}/{L}x{A}.jpg`; o download não leva cabeçalho de autorização e a URL não tem query | observado | cliente de referência externo, URL de capa | alta no formato; não testei a rede nesta tarefa |
| E12 | a mesma regra do UUID vale para vídeo de capa, com lados 80, 160, 320, 640, 750, 1080 e 1280, validada com `Range` 206 | observado | observação de capa animada em cliente de referência externo | alta para vídeo |
| E13 | a lista de lados vale também para imagem estática | inferência | E11 usa 320; `Artwork_File_Meta` do OAS exemplifica 80 | média |
| E14 | `Artwork_File.href` do OAS é URI pronta com `width` e `height`; o host não consta no OAS | observado | OAS, `Artwork_File`, `Artwork_File_Meta` | alta na existência; baixa no formato |
| E15 | o OAS declara 429 sem declarar `Retry-After`; clientes maduros respeitam `Retry-After` com teto de 30 s | observado | OAS; prática de clientes HTTP externos | média |
| E16 | token `client_credentials`: 1 h, não persistido, não toca playback (401/6004) | observado | OAS e observação de sessão de catálogo no serviço | alta |
| E17 | a Home oficial é feita de módulos dinâmicos com título, ação de play e itens; fileiras como `Recently played`, `Mixes & Radio`, `Album picks`, `Discover more` | observado | UI do serviço de referência, home | alta |
| E18 | artista: imagem, nome, seguidores, biografia, `Top tracks`, discografia por álbum, EP e single, relacionados | observado | UI do serviço de referência, artista | alta no cabeçalho; média nas demais |
| E19 | álbum: capa, título, artista, tipo, faixas com selo explícito e selo de qualidade; faixa indisponível e prévia são estados | observado | UI do serviço de referência, álbum | alta |
| E20 | seções de busca: `Artists`, `Albums`, `Tracks`, `Playlists`, `Videos`, mais `Top results` | observado | UI do serviço de referência, busca | alta |
| E21 | artista na referência: top faixas em páginas de 50; álbuns por filtro (`ALBUMS`, `EPSANDSINGLES`, `COMPILATIONS`) em páginas de 100, mais novos primeiro, com a mesma edição repetida | observado | cliente de referência externo, listagem de artista | alta |
| E22 | o material de referência não descreve como a home oficial se comporta sem login; só consta `You must log in to access that page` | lacuna | UI do serviço de referência, login; busca nas telas | alta (a lacuna existe) |
| E23 | a busca complementar não trouxe nada sobre catálogo do TIDAL | observado | busca de texto no material de pesquisa | alta |
| E24 | a home deslogada é montada com `HOME_FREE` ou `HOME_STATIC` e tem artistas | inferência | E1, E2, E22 | baixa |
| E25 | `HOME_FREE` é a home sem conta | inferência | nome do tipo e E2 | baixa |

O contrato não depende de E24 nem de E25: se o core não achar fonte para
`popular_artists`, devolve a home sem a seção (decisão em aberto 2).

## 11. Fixtures e testes

Novos fixtures, sem token, JWT, URL assinada ou dado de usuário. Imagens usam o
host fictício `images.example`.

| Caminho | Conteúdo |
| --- | --- |
| `fixtures/requests/catalog.home.json` | home com `limit` e `locale` |
| `fixtures/requests/catalog.artist.json` | artista por `id` |
| `fixtures/requests/catalog.album.json` | álbum por `id` |
| `fixtures/requests/catalog.playlist.json` | playlist por `id` |
| `fixtures/requests/catalog.more.json` | continuação por `cursor` |
| `fixtures/responses/catalog.home.json` | home `guest` com seção pessoal sinalizada |
| `fixtures/responses/catalog.home.user.json` | home `user` |
| `fixtures/responses/catalog.artist.json` | artista com `top_tracks` e `albums` |
| `fixtures/responses/catalog.album.json` | álbum com `tracks` |
| `fixtures/responses/catalog.playlist.json` | playlist com `tracks` |
| `fixtures/responses/catalog.more.json` | continuação de `popular_artists` |
| `fixtures/responses/catalog.playlist.unauthorized.json` | `unauthorized` retentável |
| `fixtures/responses/catalog.more.invalid_cursor.json` | `invalid_request` |
| `fixtures/responses/catalog.home.rate_limited.json` | `rate_limited` com `retry_after_seconds` |
| `fixtures/responses/search.sections.json` | busca com `sections` |
| `fixtures/compat/v1_5/hello-server.json` | hello v1.5 aceito por parser v1.6 |

Testes:

1. Cobertura: 34 métodos e 12 eventos, cada método com request e response.
2. Roundtrip de toda a árvore de fixtures.
3. Hello anuncia `catalog.browse` e `catalog.guest`; hello v1.5 continua válido.
4. Tipos: seção pessoal deslogada tem `items` vazio; `type`, `kind` e `layout`
   desconhecidos sobrevivem ao roundtrip; id de faixa é inteiro decimal.
5. `FakeDaemon`: home `guest`, depois `user` após login; detalhes; `unauthorized`
   em playlist pessoal deslogado; `catalog.more` com cursor válido e inválido;
   `limit` fora da faixa.
6. Schema rejeita: `catalog.artist` sem `id`; `catalog.more` sem `cursor`; `limit` 0
   e 101; `ImageTemplate` com `?`, `#` ou `@`, ou sem `{size}`; `CatalogItem` sem
   `title`; id de faixa não numérico; seção `requires_session` com itens.

## 12. Fora de escopo

- `catalog.mix`, vídeo, créditos, rádio de artista e favoritos.
- Imagem fora do formato quadrado e capa animada.
- Seguir, bloquear e outras ações de conta.
- Pesquisa por tipo com filtro (`Filter albums`); fica para spec de busca.
- Estado offline com página guardada.
- Qualquer mudança em `play`, `queue.*` ou `status`.

## 13. Decisões em aberto

1. **Requests serializados.** O wire v1 serializa requests por conexão: um
   `catalog.*` lento atrasa `pause` e `status`. Recomendação: o core impõe teto de
   8 s por chamada de catálogo e responde `internal` retentável; o cliente usa
   `ttl_seconds`; a v1.7 avalia respostas fora de ordem por `id`.
2. **Fonte de `popular_artists` sem login.** O OAS não tem endpoint de artistas
   populares. Recomendação: o core usa o módulo de artistas da página de home gratuita,
   e, se ele não existir, uma lista curada de ids resolvida em `/artists` e ordenada
   por `popularity`. Validar com chamada real antes de implementar (E24, E25).
3. **`mix` e `video`.** Aparecem em home (E10, E17), mas não têm método de detalhe.
   Recomendação: o core filtra esses tipos da home enquanto não houver
   `catalog.mix`; se passarem, o cliente os trata como não navegáveis.
4. **`track` x `CatalogItem`.** `track` devolve `id` inteiro e objeto aberto.
   Unificar muda tipo de campo, o que é quebra. Recomendação: método novo
   `catalog.track` na v1.7, e `track` fica como está.
5. **`locale` e `country`.** Recomendação: o cliente envia `locale` do sistema
   em toda chamada e omite `country`; o core usa o país da sessão e, deslogado, o
   da região do sistema que o core receber na inicialização.
6. **Validade do cursor.** Recomendação: cursor autocontido (carrega o cursor
   do serviço e o contexto) para sobreviver a reinício do core; vida mínima de
   uma hora.
7. **Apresentação de seção pessoal.** `requires_session` com itens vazios ou
   omissão da seção. Recomendação: sinalizar, para o cliente mostrar o convite de login
   no lugar certo; o core omite quando o produto não quiser convite.
8. **Imagem não quadrada.** Banner e foto de artista em outra proporção. Recomendação:
   minor futuro com `image_ratio` ou lista de imagens por item.
9. **Formato do `href` da v2.** Se o core usar `Artwork_File.href`, precisa extrair
   o `image_id` do caminho; se o formato não bater, omite `image_id` (E14).
10. **`quality` do item.** Mapear de `mediaTags` do serviço. Recomendação: só preencher
    com `LOSSLESS` ou `HI_RES_LOSSLESS` quando a etiqueta existir; nunca inventar `HIGH`.
11. **Offline.** Servir a última página guardada com `ttl_seconds: 0`. Recomendação:
    spec própria do core depois do cache de catálogo.

## 14. O que cada camada implementa

### Core

1. Obter credencial de serviço sem usuário (`client_credentials`), em memória, com
   renovação, e usá-la quando não há sessão. Anunciar `catalog.guest` só quando isso
   funcionar de fato.
2. Montar `CatalogPage` a partir de páginas dinâmicas e relações do serviço; mapear módulos
   para `kind`; deduplicar; ordenar álbuns do mais novo para o mais antigo.
3. Cursor opaco autocontido; `seed` estável por sessão.
4. Produzir `image_id` e `ImageTemplate`; nunca expor token, URL assinada nem host de API.
5. Limpar marcação da biografia e limitar `description`.
6. Aplicar teto de tempo por chamada e mapear erros: 401 pessoal para `unauthorized`,
   404 para `not_found`, 429 para `rate_limited`, resto para `internal`.
7. Recarregar token e invalidar cursores em `auth.changed`.

### Despacho e root

1. O despacho mapeia os cinco métodos para a API do core; o root anuncia
   `catalog.browse` e `catalog.guest` e expõe o resultado.
2. Subir sem sessão e responder `catalog.*` deslogado (spec do v1.5, seção 4).
3. Manter o hello e a ordem de eventos; nenhum evento novo.

### Cliente

1. Consultar capabilities antes de desenhar Home, artista, álbum e playlist.
2. Home deslogada com `catalog.home`, convite de login e recarga em `auth.changed`.
3. Navegação por `type` e `id`; seções por `kind`, apresentação por `layout`; tipos e
   kinds desconhecidos degradam sem erro.
4. Imagens pelo template, no menor lado que cobre o cartão, com cache de disco e placeholder.
5. `unauthorized` ao tocar: abrir o login; manter o contexto da tela.

## 15. Critérios de aceite

- [x] `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test` e `cargo test --features fake` verdes.
- [x] `scripts/validate_fixtures.py` valida os novos fixtures contra o schema.
- [x] `docs/methods.md`, `docs/versioning.md`, `docs/status.md`, `docs/README.md`,
      `docs/errors.md` e `CHANGELOG.md` atualizados.
- [x] `PROTOCOL_MINOR` = 6 e crate `0.4.0`.
- [x] Nenhum campo, método ou evento existente removido.
- [x] Core implementa os cinco métodos e os erros do contrato.
- [ ] Despacho e root integrados e cliente consumindo `catalog.*`.
