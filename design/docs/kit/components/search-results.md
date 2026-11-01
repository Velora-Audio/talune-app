# Search results

Resultados de busca com top result e seções por tipo.

## Anatomia

Top result em destaque (capa grande, nome, tipo, play); abas All,
Tracks, Albums, Artists, Playlists; seções com "ver tudo"; sugestões
recentes sob o campo vazio.

## Medidas

Top result com capa 200–240 e título `sizeTitle` 32. Fileiras de cards
152–178; card grande 285–316. Linha de faixa 48 com capa 40.

## Tokens

`type.sizeTitle`, `radius.art` na capa, `color.surface` no cartão de
top result, `motion.base` 200 ms na troca de aba.

## Estados

- Vazio inicial: texto orientando a busca com buscas recentes.
- Carregando: spinner após 300 ms, sem shimmer.
- Sem resultado: vazio explicativo por aba.
- Erro: mensagem com retry.
- Offline: aviso com ação de tentar de novo.

## Comportamento

Busca dispara após pausa de digitação; recentes aparecem sob o campo
e apagam por item ou tudo. Aba All mostra top result mais trechos de
cada seção; abas de tipo mostram grade ou lista completa. Card abre o
detalhe; botão de contexto abre o menu sem navegar.

## Acessibilidade

Campo com papel de busca e botão de limpar. Resultados em regiões por
seção com título; top result é o primeiro item da ordem de tabulação.
Anuncia contagem de resultados por seção.
