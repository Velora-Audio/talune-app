# Talune Design

Fonte única de tokens, tipografia, cor, movimento e assets do Talune. Esta é a
área `design/` do monorepo; as fontes Geist estão commitadas em `assets/fonts/`
com a SIL OFL 1.1.

## Estado

Tokens v3 definidos, kit de UI desktop/mobile e especificação de telas. O
cliente Svelte 5 + Tauri 2 existe em `client/` e consome o token CSS. Os
geradores atuais emitem XAML, Swift e Kotlin; a exportação CSS vive na branch
`feat/TAURI-SVELTE-css-export` até entrar na linha principal.

## Estrutura

```
tokens/      JSON canônico
assets/      fontes, ícones, logos e splash
generators/  geração dos artefatos de token
docs/        princípios, tokens e acessibilidade
```

## Uso

- Cliente Svelte 5 + Tauri 2: custom properties geradas do token, nos cinco
  alvos.
- O cliente não declara cor literal; `client/scripts/css-contrato.mjs` trava
  `oklch()`/hex/rgb/hsl autorais.

## Comandos

```bash
python generators/validate.py
python generators/gen_tokens.py
python generators/preview/build.py --check
```

`generated/` é ignorado pelo git; o preview é versionado.

## Documentação

- [Arquitetura](docs/architecture.md)
- [Rota](docs/route.md)
- [Status](docs/status.md)
- [Tokens](docs/tokens.md)
- [Cor](docs/color.md)
- [Tipografia](docs/typography.md)
- [Movimento](docs/motion.md)
- [Acessibilidade](docs/accessibility.md)
- [Kit de UI](docs/kit/README.md)
- [Galeria do kit](docs/kit/preview/index.html)
- [Contrato de telas](docs/kit/port-contract.md)
- [ADR 0001](docs/adr/0001-tokens-source.md)

## Licença

Licenciada sob a Apache License, Version 2.0. Ver [LICENSE](LICENSE); as fontes seguem a OFL em
`assets/fonts/` (licença própria, ver NOTICE na raiz).
