# Origem da fila na barra do player

Data: 2026-11-08. Wire: 1.18. Contrato: `QueueSource` em `talune-protocol`.

## Objetivo

Mostrar, abaixo do título e do artista, de onde a fila foi iniciada. A linha vem
do campo `source` que o core devolve em `status`, em `queue.get` e nos eventos de
playback, e que o cliente envia ao iniciar a reprodução.

## Contrato

```rust
pub struct QueueSource {
    pub kind: String,
    pub title: String,
    pub item_type: Option<String>,
    pub item_id: Option<String>,
}
```

Kinds: `library`, `search`, `album`, `artist`, `playlist`, `section`.

O shell não deriva nem inventa a origem: `QueueStatus` e `QueueView` carregam o
`source` tipado. Fonte sem `kind` ou sem `title` é descartada.

## Regra de exibição

| `kind` | Linha |
| --- | --- |
| `library` | `♪ Músicas` |
| `search` | `♪ Busca` |
| `album` | `◉ <title>` |
| `artist` | `♪ <title>` |
| `playlist` | `♪ <title>` |
| `section` | `♪ <title>` |

- Sem `source` no estado, a linha não aparece (R8).
- `kind` fora da tabela ou título vazio não inventam linha.
- O glifo é `aria-hidden`; o texto acessível é `Tocando de: <linha>`.
- Com `item_type` e `item_id`, a linha vira link para
  `#/detail/<id>?tipo=<item_type>`. `library` aponta para `#/library` e
  `search` para `#/search`.

## Intenção enviada pelo cliente

| Tela | Ação | `kind` |
| --- | --- | --- |
| Home | faixa no trilho | `section` (título do trilho) |
| Home | capa de álbum, artista ou playlist | tipo do cartão |
| Detalhe | play ou embaralhar do cabeçalho | tipo do item da página |
| Detalhe | faixa ou cartão de seção extra | tipo do item ou `section` |
| Busca | faixa da lista | `search` |
| Busca | capa de álbum, artista ou playlist | tipo do cartão |
| Biblioteca | "Embaralhar e tocar" | `library` |

O título vem do item que o core já devolveu; o cliente não o deriva.
