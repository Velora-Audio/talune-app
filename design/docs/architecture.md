# Arquitetura de design

## 1. Fonte

```
tokens/talune.tokens.json
        │
        ├── tokens/platform/*.json    (só diferenças)
        │
        ├── XAML ResourceDictionary  (Windows)
        ├── Swift extensions         (Apple)
        └── Compose theme            (Android)
```

Nenhum app tem paleta própria. O kit em `docs/kit` descreve como esses
valores viram componente e layout.

## 2. Camadas

| Camada | Conteúdo |
| --- | --- |
| token | valor bruto de cor, tipo, espaço e movimento |
| tema | mapeamento semântico |
| kit | especificação de componente, estado e layout |
| componente | botão, capa, badge, linha de faixa |
| tela | composição no app |

## 3. Contrato

- Token tem nome estável e valor tipado.
- Nome semântico, não visual (`textSecondary`, não `cinza2`).
- App consome tema; não consome token bruto quando existe alias.
- Mudança de token gera PR nos apps.

## 4. Assets

- Ícone e logo em SVG.
- Splash por plataforma.
- Fonte só com licença de distribuição.
