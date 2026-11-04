# Padrões

## 1. Estados

Todo componente e toda tela declaram: default, hover, pressed, focus,
disabled. Quando fizer sentido: selected, loading, error, offline, empty.

| Estado | Regra |
| --- | --- |
| hover | só ponteiro; nunca em toque |
| pressed | overlayPressed e escala 0.98 a 0.95 |
| focus | anel de size.focusRing, offset 2, sempre visível |
| disabled | opacidade disabled, sem ponteiro nem foco |
| selected | overlaySelected e marcador textual |
| loading | skeleton com a medida final; após 10 s, ação de repetir |
| error | mensagem curta, sem código técnico, ação clara |
| offline | banner dispensável; biblioteca local continua |

## 2. Foco

- Ordem segue a leitura: rail, header, conteúdo, player, overlay.
- Overlay prende o foco e devolve ao fechar.
- Nenhuma tela perde foco ao trocar de faixa.
- TV usa foco ampliado; D-pad e densidade têm spec própria.

## 3. Carregamento

- Skeleton replica a grade final; não usa spinner de tela cheia.
- Spinner só dentro de botão ou de ícone de estado.
- Após 10 s sem resposta, oferece repetir.
- Busca mantém resultados antigos até os novos chegarem.

## 4. Erro e vazio

- Vazio explica o que falta e oferece o próximo passo.
- Erro nomeia o problema em linguagem de gente.
- DRM e indisponibilidade não oferecem ação falsa.
- Detalhe técnico fica atrás de "Ver detalhes".

## 5. Movimento

| Evento | Duração |
| --- | --- |
| hover e foco | fast 150 |
| painel e sheet | base 200 |
| troca de tela | slow 300 |
| crossfade de capa | cover 300 |
| tint da capa | tint 450 |
| backdrop | backdrop 800 |

Easing padrão `cubic-bezier(0.2, 0, 0, 1)`; saída
`cubic-bezier(0.4, 0, 1, 1)`.

Reduced motion remove zoom de fundo, parallax e crossfade de capa. Nada
pisca mais de três vezes por segundo.

## 6. Acessibilidade

- Contraste 4.5:1 para texto normal, 3:1 para texto grande, ícone e foco.
- Cor nunca é o único indicador.
- Todo controle tem nome acessível.
- Alvos: 32 desktop, 44 iOS, 48 Android.
- Texto essencial não é cortado; elipse só em título de lista, com tooltip.

## 7. Teclado

| Ação | Desktop |
| --- | --- |
| play/pause | espaço |
| seek 5 s | setas |
| seek 30 s | Shift + setas |
| busca | Ctrl/Cmd + F |
| configurações | Ctrl/Cmd + P |
| histórico | Alt/Option + setas |
| tela cheia | F11 |

## 8. Copy

- Título de tela em caixa normal; label de seção em caixa alta.
- Verbo no infinitivo em ação: "Reproduzir", "Adicionar".
- Erro sem culpa: "Não foi possível conectar", não "Você falhou".
- Número com unidade: "24/96 FLAC", "3 faixas".
- Silêncio quando a ação é óbvia; toast só para consequência.

## 9. Formatação

- Tempo: `m:ss`; acima de 1 h, `h:mm:ss`.
- Contagem: `numeric` com números tabulares.
- Data relativa até 7 dias; depois, data absoluta.
- Tamanho de arquivo em MB/GB com uma casa decimal.

## 10. Imagens

- Capa sempre quadrada, recorte cover.
- Placeholder com glifo, nunca área vazia.
- Fundo derivado da capa com lightness ~30%, nunca branco.
- Falha de imagem não quebra a linha; cai no placeholder.
