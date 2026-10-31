# Layout desktop

Vale para Windows e macOS. Números vêm de `size` no token.

## 1. Grade

```text
┌──────────┬─────────────────────────────────────────────┐
│          │ top bar 56                                  │
│ rail 240 ├─────────────────────────────────────────────┤
│          │                                             │
│          │ conteúdo (padding 20, gap 40)               │
│          │                                             │
├──────────┴─────────────────────────────────────────────┤
│ player bar 88                                          │
└────────────────────────────────────────────────────────┘
```

- Janela mínima: 960×640.
- Conteúdo máximo: 1440, centralizado acima disso.
- Fila de 360 entra à direita do conteúdo a partir de 1440; abaixo disso é
  overlay sobre o conteúdo.
- Top bar e player bar não rolam.

## 2. Rail

| Estado | Largura | Conteúdo |
| --- | --- | --- |
| expandido | 240 | marca, navegação, rodapé |
| colapsado | 72 | só ícones, com tooltip |

- Itens: Início, Busca, Biblioteca, Favoritos, Playlists.
- Rodapé: Configurações, perfil, estado da conexão.
- Item ativo: fundo `overlaySelected`, barra de 2 px em `accent` à esquerda e
  texto `textPrimary`.
- Item inativo: texto `textSecondary`; hover `overlayHover`.
- Colapso manual persiste; abaixo de 1024 colapsa automático.

## 3. Top bar

- Altura 56, padding horizontal 20.
- Esquerda: voltar e avançar (histórico próprio da UI).
- Centro: campo de busca com largura máxima de 460.
- Direita: título da tela em `title` só quando não houver busca; ações
  contextuais.
- Fundo `background` com borda inferior `border` quando o conteúdo rolar.

## 4. Player bar

Três zonas: esquerda, centro e direita.

- Esquerda (flexível): capa 52, título `body`, artista `bodySmall`, botão de
  favoritar.
- Centro: transporte (anterior, play/pause, próximo) e progresso com tempos.
- Direita: letra, fila, qualidade, volume, dispositivo.
- Altura 88; capa 52; progresso de 4 px de altura, com área de toque de 16.
- Bit-perfect e tier sempre visíveis quando ativos.
- Clique na capa ou no título abre Now Playing.

## 5. Now Playing

Takeover de duas colunas.

- Esquerda: capa de 500 a 620, título `display`, artista `subheading`, meta.
- Direita: abas Letra, Créditos, Fila.
- Fundo: cor dominante da capa em lightness ~30%, escurecida; nunca branco.
- Player bar permanece na base.

## 6. Fila

- Painel de 360 com cabeçalho de 56 e lista de linhas de 48.
- Reordenar por arraste; item atual com `accent` e barra de 2 px.
- Ações por linha: tocar agora, remover, mover para o topo.

## 7. Overlays

| Camada | z-index | Comportamento |
| --- | --- | --- |
| menu | 100 | fecha com clique fora e Esc |
| fila overlay | 100 | cobre conteúdo, não a player bar |
| sheet | 200 | usado só em janela estreita |
| dialog | 300 | foco preso, Esc fecha |
| toast | 400 | 4 s, sem foco |

## 8. Foco e teclado

- Ordem: rail, top bar, conteúdo, player bar, overlays.
- Foco visível com anel de `size.focusRing`.
- Atalhos: espaço play/pause, setas seek, Ctrl/Cmd+F busca, Ctrl/Cmd+P
  configurações, F11 tela cheia.
- Foco nunca é perdido ao trocar de faixa.

## 9. Estados

- Vazio: mensagem centralizada com ação única.
- Carregando: skeleton com a mesma grade; sem spinner infinito.
- Erro: cartão de 480, `surfaceRaised`, raio 8, elevação 3, ação de repetir.
- Offline: faixa persistente acima do conteúdo, sem bloquear a biblioteca
  local.
