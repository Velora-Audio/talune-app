# Versionamento

## 1. Regra

A wire e o artefato têm linhas de versão separadas.

- Wire `MAJOR.MINOR`: contrato falado pelo engine e pelo cliente. Não tem
  PATCH.
- Artefato `MAJOR.MINOR.PATCH`: versão do crate no manifesto, consumida pelo
  core.

Na wire:

- `major`: quebra compatibilidade.
- `minor`: adiciona campo opcional, método ou capability.
- Correção sem mudança de wire sobe PATCH do crate, não da wire.

Major igual é compatível. Minor do servidor pode ser maior que o do cliente.
A tag `vX.Y.Z` nomeia a wire, com o terceiro número sempre `0`; a versão do
crate fica no `Cargo.toml` e na entrada do `CHANGELOG.md`. Tag exige entrada
`## [X.Y.Z]` e só o dono a cria. A regra completa está no ADR 0003 da raiz
(`docs/adr/0003-wire-and-artifact-versioning.md`).

## 2. O que é aditivo

- Campo opcional em struct.
- Método novo, anunciado em `capabilities`.
- Evento novo.
- Código de erro novo.

## 3. O que é quebra

- Remover campo, método ou evento.
- Mudar tipo de campo.
- Mudar semântica de método existente.
- Tornar campo obrigatório.
- Enum fechado no wire format.

## 4. Capabilities

O servidor anuncia no hello:

```json
{"type":"hello","protocol":{"major":1,"minor":10},"server":{"name":"taluned-win","version":"0.1.0"},"capabilities":["playback","library","catalog","lyrics","events","auth","auth.device","auth.external","catalog.browse","catalog.guest"]}
```

O cliente usa a lista para decidir o que mostrar. Método ausente devolve
`unsupported_method`; capability ausente devolve `unsupported_capability`.

| Capability | Desde | Significado |
| --- | --- | --- |
| `catalog` | v1.0 | busca, sugestão e faixa |
| `library` | v1.0 | stats, sync e, desde v1.8, `library.query`; desde v1.19, `library.recents*`; desde v1.20, `library.history` e `library.recentAlbums` |
| `auth`, `auth.device` | v1.5 | `auth.login`, `auth.logout` e device flow |
| `auth.external` | v1.7 | `auth.login` com `flow: "external"` e `auth.complete` |
| `catalog.browse` | v1.6 | os cinco métodos `catalog.*` existem |
| `catalog.guest` | v1.6 | `catalog.*`, `search`, `suggest` e `track` respondem sem sessão |
| `catalog.feeds` | v1.15 | `catalog.home` roteia por `feed` (`for_you`, `editorial`, `uploads`) |
| `images` | v1.18 | `image.get` devolve os bytes de `CatalogItem.image_id` (UUID de molde ou ticket) |
| `videos` | v1.18 | `video.get` devolve o clipe de `CatalogItem.video_cover_id`, sempre no maior tamanho da escada desde v1.19 |
| `settings` | v1.18 | `settings.get` e `settings.set` aceitam `cover.quality` (depreciada desde v1.19), `cover.animated` e `cover.cache_budget_mb` |
| `cache_covers` | v1.19 | `cache.stats`, `cache.prune` e `cache.clear` aceitam `scope: "covers"` |
| `library.write` | v1.19 | `library.save` e `library.remove` |
| `collection.extras` | v1.19 | `collection.saveLater*` e `collection.purchases` |
| `collection.mixes` | v1.21 | `collection.mixes` devolve os mixes pessoais e favoritos em seções `mix_list` |
| `collection.feed` | v1.22 | `collection.feed` devolve as novidades de quem o usuário segue, com selo de visto e total de não vistos |
| `scrobble` | v1.19 | `scrobble.status`, `scrobble.login`, `scrobble.complete` e `scrobble.logout` |

Cliente v1.7 com servidor v1.6 não vê `auth.external` e cai no device. Servidor
v1.6 responde `unsupported_method` em `auth.complete`. Cliente v1.6 com servidor
v1.5 não vê `catalog.browse` e cai no comportamento anterior. Servidor v1.6 sem
`catalog.guest` exige sessão e o cliente mostra o login em vez de chamar
`catalog.*`.

Cliente v1.8 com servidor v1.7 não vê `library.query` e mantém a tela de
biblioteca anterior. Servidor v1.7 responde `unsupported_method` em
`library.query`. O evento `playback.state` de servidor v1.7 continua válido sem
`position_ms` e `duration_ms`.

Cliente v1.9 com servidor v1.8 não envia os campos novos de `search`: o
servidor v1.8 ignora `scope`, `types`, `sort`, `reverse` e `filters` e responde
só catálogo. O cliente lê `hello.protocol.minor` e só usa os campos novos com
minor pelo menos 9; sem esse gate a busca de biblioteca cairia no catálogo sem
aviso. O servidor v1.9 aceita request v1.8 sem os campos e usa `catalog` com
`relevance`. Nenhuma capability nova é necessária, porque `search` já existia
e `library` cobre a biblioteca local.

Cliente v1.10 com servidor v1.9 não chama `queue.shuffle` nem
`queue.unshuffle`: o servidor responde `unsupported_method` e o cliente mantém
o shuffle na UI. O gate é `hello.protocol.minor` pelo menos 10; não há
capability nova porque `playback` já cobre a fila. Servidor v1.10 aceita
`queue.get` v1.9 sem `seed` e `shuffled` e devolve os dois campos opcionais
quando a fila estiver embaralhada.

Cliente v1.12 com servidor v1.13 ignora os campos novos (`repeat` em
`playback.state`, metadados em `track.started`, `output`, `converted`,
`fallback`) e nunca envia `repeat.set` nem `scope`; servidor v1.13 aceita
request v1.12 sem os campos e, para `repeat` minúsculo no snapshot, o schema
aceita as duas formas. Cliente v1.13 com servidor v1.12 só envia `repeat.set`
e `scope` com `hello.protocol.minor >= 13`; abaixo disso mantém o ciclo de
repeat local desabilitado e o sorteio local, porque o engine antigo responderia
`unsupported_method` ou ignoraria o `scope` e embaralharia a fila atual.

Cliente v1.13 com servidor v1.14 ignora `auth.profile` por regra (campo
desconhecido é ignorado) e continua logando normalmente; servidor v1.14
aceita request v1.13 sem o campo e devolve `profile: None` onde o core ainda
não resolveu o perfil. Cliente v1.14 com servidor v1.13 só lê `profile` com
`hello.protocol.minor >= 14`; abaixo disso trata o usuário como sem nome
(controle desabilitado, sem inferência). Sem capability nova, porque `auth`
já cobre o login.

Cliente v1.14 com servidor v1.15 ignora `feed` e recebe o feed padrão
(`for_you`). Cliente v1.15 com servidor v1.14 não vê `catalog.feeds` e só usa
`feed` quando `hello.protocol.minor >= 15`; abaixo disso manda `catalog.home`
sem o campo. Servidor v1.15 aceita request v1.14 sem `feed` e responde
`for_you`. `feed` desconhecido nunca cai no padrão: responde
`invalid_request`.

Cliente v1.18 com servidor v1.19 ignora os campos e métodos novos e continua
recebendo `cover.quality` como `"maximum"`; o efeito é o mesmo do valor
depreciado. Servidor v1.19 aceita request v1.18 sem `scope`, sem
`cover.cache_budget_mb` e sem os campos novos dos detalhes. Cliente v1.19 com
servidor v1.18 não vê `cache_covers`, `library.write`, `collection.extras` nem
`scrobble` e só usa os métodos novos com `hello.protocol.minor >= 19`; abaixo
disso mantém o comportamento anterior, sem simular grupo de cache, menu de
recentes ou scrobble. O `CatalogPage.feeds` ausente significa só o feed atual.

Cliente v1.19 com servidor v1.20 não chama `library.history` nem
`library.recentAlbums` e ignora `library.historyChanged`. Cliente v1.20 com
servidor v1.19 só chama os dois métodos com `library` anunciada e
`hello.protocol.minor >= 20`; abaixo disso o servidor responderia
`unsupported_method` e o cliente desabilita o histórico do painel da fila e a
página de adições por álbum, sem montar a lista a partir de `library.query`.
Não há capability nova, porque `library` já cobre a biblioteca local.

Cliente v1.20 com servidor v1.21 não chama `collection.mixes` e mantém a tela
"Mixes e rádios" escondida. Cliente v1.21 com servidor v1.20 só chama o método
com `collection.mixes` anunciada e `hello.protocol.minor >= 21`; abaixo disso o
servidor responderia `unsupported_method` e o cliente não simula a lista. A
capability não promete sessão: sem usuário logado o método responde
`unauthorized`.

Cliente v1.21 com servidor v1.22 não chama `collection.feed` e mantém a rota
Feed no convite. Cliente v1.22 com servidor v1.21 só chama o método com
`collection.feed` anunciada e `hello.protocol.minor >= 22`; abaixo disso o
servidor responderia `unsupported_method` e o cliente não simula a lista. A
capability não promete sessão: sem usuário logado o método responde
`unauthorized` e a tela mostra login, não erro.

## 5. Depreciação

1. Marcar na spec.
2. Manter por um minor completo.
3. Remover só no próximo major.
