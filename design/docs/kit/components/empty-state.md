# Estado vazio e erro

## Anatomia

Ícone ou capa placeholder de 42, título `heading`, corpo `bodySmall` com
largura máxima de 420, uma ação. Centralizado no espaço disponível.

## Tamanhos

| Medida | Desktop | Mobile |
| --- | --- | --- |
| ícone | 42 | 40 |
| largura do texto | 420 | tela menos 64 |
| espaço entre elementos | 12 | 12 |
| ação | botão secundário | botão largura total |

## Tokens

`color.textMuted`, `color.textPrimary`, `color.textSecondary`,
`color.danger`, `space.md`, `space.lg`, `radius.md`.

## Variantes

| Variante | Título | Ação |
| --- | --- | --- |
| vazio | o que falta | ação que resolve |
| busca sem resultado | "Nada encontrado" | limpar busca |
| erro de rede | "Sem conexão" | repetir |
| erro de áudio | "Dispositivo indisponível" | escolher outro |
| DRM | "Faixa indisponível" | nenhuma |
| offline | "Você está offline" | tentar de novo |

## Comportamento

- Após 10 s de carregamento, ofereça repetir; não deixe spinner infinito.
- Mensagem de erro não mostra código técnico; detalhe fica em "Ver detalhes".
- Estado vazio nunca é tela morta: sempre oferece próximo passo.

## Acessibilidade

- Título é o cabeçalho da região.
- Ação é o próximo item de foco.
- Ícone é decorativo quando o texto já explica.
