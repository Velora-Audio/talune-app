# Spec — Gestão da coleção: filtros, seleção múltipla e ações em massa

Data: 2026-11-11. Repo: `talune-client`. Wire: 1.24 (`queue.append`,
`downloaded` na coleção, `sort` opcional). Depende de `queue-append`.

## 1. Problema

A Coleção lista, ordena e toca — mas não deixa **administrar**. Não há filtro
de baixados, não há busca dentro da coleção, não há seleção múltipla, e a
única ação por item é o coração da faixa. Remover dez álbuns exige dez
navegações.

## 2. Filtros

Barra entre o cabeçalho e a lista, só nos grupos que têm filtro no contrato:

| Grupo | Chips | Parâmetro |
| --- | --- | --- |
| Álbuns | Tudo, Baixados | `downloaded` |
| Artistas | Tudo, Baixados | `downloaded` |
| Músicas | Tudo, Baixados | `downloaded` |
| Playlists | Tudo | — |
| Favoritos | Tudo, Baixados | `downloaded` |

- Chip ativo usa `aria-pressed`; a troca refaz `library.query` com
  `downloaded: true|false`, do offset 0, e limpa a seleção.
- Zero resultado mostra vazio com "Limpar filtro".
- O filtro entra no mesmo pedido da paginação, nunca em memória.
- `quality` e `label` existem no core e ficam fora até existir canal no
  contrato: não inventar na UI.

## 3. Busca dentro da coleção

- Campo no cabeçalho do grupo, com debounce de 250 ms.
- Envia `search` com `scope: "library"` e `kind` do grupo; o core filtra pela
  coleção e pelo tipo.
- Contrato: `search` ganha `kind` opcional (`albums`, `artists`, `tracks`,
  `playlists`). Ausente = todos, como hoje.
- Resultado vazio mantém a lista anterior e mostra "Nada encontrado em
  <grupo>" com "Limpar busca".
- Tocar um resultado usa a mesma regra do grupo: faixa toca a partir do
  índice; álbum, artista e playlist abrem.

## 4. Seleção múltipla

Entrada: botão **Selecionar** no cabeçalho do grupo (ícone de caixa).

- Cada linha ou cartão ganha caixa de seleção à esquerda, alcançável por
  teclado; `Shift+clique` seleciona intervalo na lista.
- Barra fixa no rodapé da rota enquanto houver seleção:
  - contagem "N selecionados" em `aria-live="polite"`;
  - **Reproduzir** (só Músicas e Favoritos);
  - **Tocar a seguir** (`queue.append`, só se a seleção for de faixas);
  - **Remover da coleção**;
  - **Cancelar**.
- `Esc` sai do modo de seleção.
- Selecionar tudo da página atual, não da coleção inteira; a barra informa
  "N nesta página" quando houver mais páginas.

## 5. Remover em massa

- Confirmação obrigatória: "Remover N itens da coleção?" com o tipo e a
  contagem; ação destrutiva em vermelho.
- Executa `library.remove` item a item, em série, com progresso "3 de 10".
- Falha no meio: para e mostra "Removidos 3 de 10" com "Tentar de novo" para
  os restantes; nenhum item é removido duas vezes.
- Sucesso: lista atualizada pelo retorno do core (sem sumir item que falhou).
- Desfazer: faixa de 8 s com "Desfazer", que reenvia `library.save` dos itens
  removidos na ordem original. Sem `save` possível (item sem payload), o
  desfazer aparece desabilitado com `title` explicando.

## 6. Coração e selo

- Coração é de faixa. Linha de faixa mantém o coração atual.
- Álbum, artista e playlist usam selo **Salvo** e o menu com "Remover da
  coleção"; nunca coração, para não sugerir que o ♥ salva o contêiner.
- Salvar ou remover atualiza o estado local na resposta do core. Não existe
  `library.savedChanged` no wire: outra tela só reflete depois de reler
  (gap registrado, fora desta fatia).

## 7. Menu de item

Um único `MenuContexto` por tipo, com as ações que o contrato suporta:

| Tipo | Ações |
| --- | --- |
| Faixa | Tocar, Tocar a seguir, Ir ao álbum, Ir ao artista, Baixar (se houver), Remover dos salvos |
| Álbum | Tocar, Abrir, Ir ao artista, Remover da coleção |
| Artista | Tocar, Abrir, Deixar de seguir |
| Playlist | Tocar, Abrir, Remover da coleção |

Ação sem contrato não aparece. Nada de item desabilitado sem explicação.

## 8. Contrato e dependências

- `library.query.downloaded` já existe no contrato; o cliente passa a enviar.
- `queue.append` vem da spec de fila.
- `search.kind` é aditivo; sem ele a busca na coleção fica fora.
- `library.recentAlbums.sort` é aditivo; usado só em Recentes.
- `library.savedChanged` não existe; coração de outra tela não sincroniza ao
  vivo.

## 9. Testes

- Chip Baixados envia `downloaded: true` e zera o offset.
- Busca na coleção envia `scope: library` + `kind` e não dispara a cada tecla.
- `Shift+clique` seleciona intervalo; `Esc` limpa.
- Barra mostra contagem, e "N nesta página" quando `total > itens.length`.
- Remover em massa pede confirmação e não remove sem ela.
- Falha no meio mantém os restantes selecionados e permite repetir.
- Desfazer reenvia os itens na ordem original.
- Álbum não mostra coração.
- Menu não mostra ação sem contrato.

## 10. Fora desta fatia

- Arrastar para reordenar a coleção customizada.
- Filtro por qualidade, selo ou gênero na UI.
- `library.savedChanged` e sincronização ao vivo entre telas.
- Remover a coleção inteira de um tipo.
