# Tokens

Arquivo canônico: [`tokens/talune.tokens.json`](../tokens/talune.tokens.json).

## Grupos

| Grupo | Exemplo |
| --- | --- |
| `color` | `background`, `textPrimary`, `accent` |
| `type` | `sizeBody`, `weightMedium`, `fallback` |
| `space` | `xs` a `xxxl` |
| `radius` | `sm`, `md`, `lg`, `pill` |
| `motion` | `fast`, `base`, `slow`, easing |

## Regras

- Unidade de espaço em pixels lógicos.
- Raio em pixels lógicos.
- Duração em milissegundos.
- Cor em hexadecimal RGB.
- Nome em camelCase.
- Token novo é aditivo; remoção exige migração nos apps.

## Geração

| Plataforma | Destino |
| --- | --- |
| Windows | `Design/Tokens.xaml` |
| Apple | `TaluneDesign/Tokens.swift` |
| Android | `design/Tokens.kt` |
