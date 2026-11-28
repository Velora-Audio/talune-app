# Generators

Scripts sem dependência externa, em Python 3. Nenhum gerador escreve direto no
repo do app; a saída é artefato versionado ou ignorado.

| Alvo | Saída | Estado |
| --- | --- | --- |
| Windows | `generated/Tokens.xaml` | gerado |
| Apple | `generated/Tokens.swift` | gerado |
| Android | `generated/Tokens.kt` | gerado |
| CSS do cliente | `generated/tokens.css`, `generated/fonts.css` | branch `feat/TAURI-SVELTE-css-export` |
| Galeria | `docs/kit/preview/index.html` | pronto |

| Script | Saída |
| --- | --- |
| `validate.py` | valida schema, hex, contraste e overrides |
| `gen_tokens.py` | `generated/Tokens.xaml`, `Tokens.swift`, `Tokens.kt` |
| `preview/build.py` | `docs/kit/preview/index.html` |

Ordem:

```bash
python generators/validate.py
python generators/gen_tokens.py
python generators/preview/build.py
python generators/preview/build.py --check
```

`generated/` é ignorado pelo git; o preview é versionado. Pares restritos,
como `textMuted` sobre `surface`, saem como aviso; contraste abaixo de 4.5:1
reprova. Nenhum gerador escreve direto no repo do app.

A exportação CSS (`tokens.css` + `fonts.css` para `client/src/styles`) ainda
vive na branch `feat/TAURI-SVELTE-css-export`; quando entrar na linha principal,
`client/scripts/sync-tokens.mjs` passa a ser o caminho de sincronização.
