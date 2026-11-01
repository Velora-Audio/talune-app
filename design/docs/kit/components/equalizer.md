# Equalizer

Equalizador gráfico e paramétrico com gráfico de resposta. O estudo
observa 10 bandas gráficas em 60–16000 Hz com ±12 dB, modo paramétrico
de até 20 bandas com ±24 dB, 26 presets gráficos e 6 paramétricos, mais
importação e correção por fone. O contrato abaixo mantém o subconjunto
do Talune; o restante é `WIP`.

## Anatomia

Chave liga/desliga; preamp com headroom automático; 10 bandas com
tipo, frequência, ganho e Q; gráfico de resposta com espectro;
presets de usuário com salvar e renomear.

## Medidas

Bandas ISO: 31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000 Hz.
Ganho ±15 dB; preamp ±12 dB; Q 0.2–10; espectro 120 bins log entre
20 Hz e 20 kHz. Altura do gráfico `size.visualizer` 160.

## Tokens

`type.sizeCaption` 12 nos rótulos de banda, números tabulares em ganho
e frequência, `color.accent` na curva de resposta, `color.textMuted`
no espectro de fundo, `motion.fast` 150 ms nos controles.

## Estados

- Desligado: controles desabilitados, resposta plana.
- Ligado: bandas ativas com curva e espectro.
- Limitador atuando: indicador discreto de redução.
- Preset modificado: selo de alteração com salvar/descartar.
- Sem dispositivo: aviso com ação de abrir saída de áudio.

## Comportamento

Tipos por banda: low shelf na primeira, high shelf na última, peak
nas demais, low/high cut opcionais. Mudança de parâmetro aplica rampa
curta sem clique. Preset guarda nome, preamp e as 10 bandas. Reset
volta ao layout ISO com resposta plana. Com bit-perfect ligado, o
estágio é pulado com aviso. `WIP`: EQ sem implementação no port; sem
importação de perfis nem correção por fone nesta versão.

## Acessibilidade

Cada banda é um grupo com sliders rotulados de ganho, frequência e Q
com valor anunciado. Gráfico decorativo com resumo textual da curva.
Tudo operável por teclado; atalho global não reservado para o EQ.
