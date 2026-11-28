# Talune Audio — Linux

Primeiro corte do backend Linux da fase 7.

## Arquitetura

```
app/engine
   │  ALSA PCM
   ├── shared ── "default" ── pipewire-alsa ── PipeWire graph ── WirePlumber ── hardware
   └── exclusive ── "hw:<card>" ────────────────────────────────────────────── hardware
```

- **PipeWire** é o grafo e o servidor de áudio da sessão.
- **WirePlumber** é a política de sessão: dispositivo padrão, perfis, rotas e
  quantum. O Talune não fala com o WirePlumber por API; ele respeita o default
  publicado e usa o plugin ALSA do PipeWire no modo compartilhado.
- **ALSA** é a camada de hardware. O modo compartilhado abre `default` (o plugin
  `pipewire-alsa`), então passa pelo grafo e pelo WirePlumber. O modo exclusivo
  abre `hw:<card>` direto, sem passar pelo PipeWire, para bit-perfect.
- `talune-audio-interface` continua sendo a porta portátil. O crate Linux só
  implementa `Output`/`OutputFactory`; não conhece catálogo, auth nem UI.

## Modos

| Modo | PCM | Bit-perfect | Uso |
| --- | --- | --- | --- |
| Shared | `default` | não | padrão; volume, roteamento e quantum do PipeWire/WirePlumber |
| Exclusive | `hw:<card>` | sim, se formato/taxa/canais baterem | opt-in do usuário; WASAPI exclusive é o análogo |

Se o exclusivo for recusado por dispositivo ocupado ou formato, o factory cai
no `default` compartilhado e declara `fallback` (`DeviceBusy` ou
`FormatUnsupported`), como o backend Windows.

## Formatos

| `PcmFormat` | ALSA |
| --- | --- |
| 16 bits / 16 válidos | `S16_LE` |
| 24 / 24 | `S24_3LE` (3 bytes empacotados) |
| 32 / 24 | `S24_LE` (container de 32) |
| 32 / 32 | `S32_LE` |

`valid_bits` diferente de `bits` só é aceito em `32/24`; o resto é
`FormatUnsupported`.

## Descoberta e seleção

- O primeiro item é sempre `default` (`Padrão do sistema (PipeWire/WirePlumber)`).
- As placas ALSA aparecem como `hw:<índice>`; o modo exclusivo usa o id
  escolhido. No shared, o padrão do WirePlumber é a fonte de verdade; a seleção
  fina de rota será feita no PipeWire nativo em uma fatia posterior.
- Em headless/CI, `devices()` lista ao menos `default`; não abre hardware.

## Limites desta fatia

- Ainda não há servidor Unix socket no áudio, cliente no `engine-pipe`, cofre
  Secret Service nem root Linux em `client/engine`. São as próximas fatias da
  fase 7.
- A medição de latência do spike está registrada na spec da fase 7; o backend
  usa período de 1024 frames e buffer de 4096 no ALSA direto.
- Native PipeWire stream (registry/quantum/route) fica para depois do root
  Linux; o plugin ALSA já entrega o caminho moderno PipeWire/WirePlumber.

## Testes

```bash
cargo test -p talune-audio-linux
```

Os testes cobrem o mapa de formatos, bytes por frame, classificação de erro e a
presença do `default`; áudio real exige um dispositivo e não roda no CI.
