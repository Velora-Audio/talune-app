# Generators

Geradores de token entram aqui. Nenhum gerador escreve direto no repo do app;
a saída é artefato versionado.

| Alvo | Saída | Estado |
| --- | --- | --- |
| Windows | `Tokens.xaml` | pendente |
| Apple | `Tokens.swift` | pendente |
| Android | `Tokens.kt` | pendente |
| Galeria | `docs/kit/preview/index.html` | pronto |

## Galeria

`preview/build.py` lê o token canônico e os overrides de plataforma, valida
formato de cor e contraste, e gera uma página HTML autocontida.

```bash
python generators/preview/build.py
python generators/preview/build.py --check
python -m unittest generators/preview/test_tokens.py -v
```

- `--check` não escreve arquivo; falha se um par de contraste obrigatório ficar
  abaixo de 4.5:1 ou se um token de cor estiver fora do formato.
- Pares restritos, como `textMuted` sobre `surface`, saem como aviso.
- `preview.css` e `preview.html.tpl` são entrada, não saída.
