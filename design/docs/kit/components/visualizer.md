# Visualizer

Visualizador de espectro da reprodução atual. Sem visualizador nativo no
estudo: o app expõe tap de áudio e API de plugin; barras e presets são
do plugin, não do app. Este componente fixa o contrato visual que o
Talune desenha por conta própria.

## Anatomia

Canvas de barras ou formas com cabeçalho (título da faixa e qualidade)
e controle de modo; opcionalmente em tela cheia sobre o now playing.

## Medidas

Altura base `size.visualizer` 160; tela cheia usa a área do takeover.
Barras logarítmicas entre 20 Hz e 20 kHz com pico suavizado.

## Tokens

`size.visualizer`, `color.accent` nas barras ativas, `color.textMuted`
no fundo do espectro, `motion.backdrop` 800 ms na transição de modo.

## Estados

- Ativo: espectro acompanha o áudio com decaimento suave.
- Pausado: congela no último quadro com selo de pausa.
- Sem áudio: fundo neutro com texto explicativo.
- Reduced motion: quadro estático atualizado a 1 Hz.
- Tela cheia: sai com Escape e devolve o foco.

## Comportamento

Modos barra e forma; troca com transição de 800 ms. Nunca rouba foco
de teclado. Em tela cheia, controles de transporte permanecem visíveis.
Desliga automaticamente em janela oculta para economizar CPU.
`WIP`: visualizador sem implementação no port; via plugin no estudo.

## Acessibilidade

Canvas decorativo oculto de leitor de tela com resumo textual
("espectro ativo, faixa X"). Sem informação exclusiva no visual;
sem flash acima de 3 Hz.
