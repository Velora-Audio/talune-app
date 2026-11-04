# Talune Design

> Repositório privado: https://github.com/Velora-Audio/talune-design

Fonte única de tokens, tipografia, cor, movimento e assets do Talune.

## Estado

Tokens v3 definidos, kit de UI desktop/mobile com 33 componentes e
especificação de telas com estados `WIP`. O design do Talune é fonte própria:
cor, tipografia e medida vêm do token e do kit; fonte única Geist/Geist Mono.
Validador e geradores existem; componentes ainda são especificação, não
código. A UI do cliente Svelte 5 + Tauri 2 existe em branches, não na linha
principal.

## Estrutura

```
tokens/      JSON canônico
assets/      ícones, logos e splash
generators/  geração para XAML, Swift e Compose
docs/        princípios, tokens e acessibilidade
```

## Uso

Cada app gera seus artefatos a partir de `tokens/talune.tokens.json`:

- Windows: `ResourceDictionary` XAML.
- Apple: Swift `Color`/`Font` extensions.
- Android: Compose theme.

Nenhum app declara cor literal.

## Documentação

- [Arquitetura](docs/architecture.md)
- [Rota](docs/route.md)
- [Status](docs/status.md)
- [Roadmap](docs/roadmap.md)
- [Tokens](docs/tokens.md)
- [Cor](docs/color.md)
- [Tipografia](docs/typography.md)
- [Movimento](docs/motion.md)
- [Acessibilidade](docs/accessibility.md)
- [UI/UX](docs/specs/ui-ux.md)
- [Referência visual](docs/specs/visual-reference.md)
- [Componentes](docs/specs/components.md)
- [Kit de UI](docs/kit/README.md)
- [Galeria do kit](docs/kit/preview/index.html)
- [Contrato de port](docs/kit/port-contract.md)
- [ADR 0001](docs/adr/0001-tokens-source.md)

## Licença

Proprietária. Ver [LICENSE](LICENSE).
