# ADR 0002 — Dono dos tipos FFI

- Status: substituído em 2026-11-04
- Data: 2026-10-31
- Contexto: protocolo v1.4, primeira UI e transporte FFI
- Substituído por: ADR 0002 da raiz (topologia) e ADR 0004 da raiz (despacho e
  composition root). `talune-ffi` e UniFFI não serão criados; o mobile usa a
  metade Rust do plugin do `talune-client` no processo.

## Decisão

1. `talune-protocol` é dono do wire JSON, do schema e dos fixtures.
2. `talune-ffi` é dono dos DTOs idiomáticos de Swift e Kotlin.
3. UniFFI é gerado a partir de `talune-ffi`, nunca de `talune-protocol`.
4. A conformidade entre FFI e IPC é provada pelos mesmos fixtures, não pela
   reutilização de tipos de wire na UI.

## Motivo

O wire é JSON e evolui por campo opcional. Swift e Kotlin precisam de tipos
próprios, com `enum` fechado onde a UI se beneficia disso, opcionais nativos e
nomes idiomáticos. Expor o tipo Rust de wire em UniFFI acoplaria a UI ao formato
JSON e impediria evoluir os dois lados em ritmo diferente.

## Consequências

- `talune-protocol` não depende de UniFFI e continua portátil.
- `talune-ffi` converte wire em DTO e é o único ponto que conhece as duas
  representações.
- Fixture novo no protocolo vira caso de conformidade no adapter FFI.
- Mudança de wire não obriga a mudar a assinatura pública da UI; obriga o
  adapter a continuar passando nos fixtures.
- Nenhum token, URL assinada ou handle de plataforma cruza a fronteira.
