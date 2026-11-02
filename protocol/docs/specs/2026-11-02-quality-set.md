# Spec — Troca de qualidade ao vivo (`quality.set`)

Data: 2026-11-02. Status: **planejado, sem implementação.** Protocolo alvo:
v1.12 (aditivo). Crate `0.10.0` quando entrar. Esta spec só desenha o
contrato; o wire vigente continua o da v1.11.

## 1. Problema

A qualidade escolhida vale só para a próxima reprodução. Mudar de Baixa para
Max exige parar, trocar e tocar de novo: a posição ouvida se perde e o usuário
repete o trecho. A escolha também é local, então cada cliente inventaria a
própria regra de "recarregar a faixa na nova qualidade".

A regra do projeto: comportamento que os quatro clientes precisam mora no
contrato e no core, não no app.

## 2. Contrato

Um método novo, aditivo:

```
quality.set
  params: { quality: "LOW" | "HIGH" | "LOSSLESS" | "HI_RES_LOSSLESS" }
  result: {}
```

- `quality` é string, não enum fechado. `HI_RES` é aceito como alias de
  `HI_RES_LOSSLESS`. Valor desconhecido é preservado no parse e o engine
  responde `invalid_request`, sem aplicar nada e sem rebaixar em silêncio.
- O resultado é vazio, como em `pause`, `exclusive.set` e `volume.set`.
- Nenhum campo de posição: a posição vem do player no momento da troca.
- Sem capability nova. `playback` já cobre estado, fila e volume; o método
  ausente em engine antigo responde `unsupported_method`.

## 3. Efeito

O engine guarda o tier pedido e recarrega a faixa atual na nova qualidade:

1. busca o manifesto do mesmo `track_id` nos formatos do tier pedido, com o
   fallback da v1 para `playbackinfopostpaywall`;
2. posiciona o novo fluxo na posição ouvida, em milissegundos, sem voltar ao
   começo da faixa;
3. renegocia a saída quando formato ou taxa mudam, aceitando queda para
   `shared` com `output.fallback`;
4. publica o resultado pelos eventos que já existem.

Durante a troca, a reprodução pode passar por `buffering`; o tempo de
silêncio é o de abrir o novo fluxo, não o da faixa inteira.

## 4. Eventos

- `track.started` é reemitido com o mesmo `track_id` e com
  `quality_tier`/`quality_label` novos. O par identifica a troca: mesma faixa,
  formato diferente. Não entra campo novo.
- `playback.state` acompanha a troca com a posição preservada, `source` e
  `buffering` quando aplicável.
- O snapshot de `status` passa a refletir o tier servido assim que o
  recarregamento conclui.
- Falha no recarregamento mantém a qualidade anterior e a faixa tocando; o
  motivo sai no evento `error` recuperável, sem matar o player.

## 5. Compatibilidade

- Tudo é aditivo: v1.11 ignora o método e continua respondendo
  `unsupported_method`.
- O cliente decide por `hello.protocol.minor`: com minor menor que 12 esconde
  o controle ao vivo e mantém a mensagem atual, "vale para a próxima
  reprodução". Nada de fallback local que recarregue a faixa por conta própria.
- `queue.shuffle` com escopo é a outra fatia da v1.12 e tem spec própria.

## 6. Fixtures

- Request: `quality.set.json` e `quality.set.alias.json` (`HI_RES`).
- Response: `quality.set.json` com `result: {}`.
- Eventos: reaproveitar `track.started.quality.json` e
  `playback.state.source.json`; a troca não pede fixture de evento nova.
- `FakeDaemon` responde `quality.set` guardando o tier e reemitindo
  `track.started` com o tier pedido.

## 7. Fora desta fatia

- Troca de qualidade sem recarregar o fluxo (emenda de segmento no mesmo
  decode).
- Tier negociado por faixa antes do play além do que a v1.11 já faz.
- Escolha de qualidade por dispositivo; o engine continua com um teto só.
