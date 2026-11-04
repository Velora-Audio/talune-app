# ADR 0001 — Envelope JSON Lines

Status: aceito em 2026-10-27.

## Contexto

Core e apps usam linguagens diferentes e transportes diferentes. O contrato
precisa ser simples de inspecionar, testar e gerar bindings.

## Decisão

1. Uma mensagem JSON por linha.
2. Quatro tipos: `hello`, `request`, `response`, `event`.
3. `request.id` monotônico por conexão.
4. `response` tem `result` ou `error`, nunca os dois.
5. `hello` negocia `major.minor` e capabilities.
6. Frame máximo de 8 MiB.

## Consequências

Positivas:

- Debug com `cat`, `jq` e log de linha.
- Fixtures legíveis.
- Funciona em pipe, socket e transporte in-process. O FFI citado no plano
  original não será criado; o mobile usa o core no processo (ADR 0004 da raiz).

Negativas:

- JSON é maior que binário.
- Requests serializados por conexão na v1.
- Binário exige base64.

## Alternativas descartadas

- Protobuf: schema e toolchain extras para ganho irrelevante no volume atual.
- CBOR: menos legível e sem ganho de produto.
- REST local: sem eventos e sem framing simples.
