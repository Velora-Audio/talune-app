# Áudio do clipe: PCM do core, som pelo `audio-out`

Escolha do spike (Task 3): o `alhazen-core` decodifica o áudio e o `Clip`
empurra o PCM resultante para uma saída do nosso `audio-out`. Nenhum cpal no
meio — só o nosso ALSA.

## Por que não o `audio-output` do core

O `audio-output` do core puxa `cpal 0.18 → alsa 0.11 → alsa-sys 0.4`, e o
nosso `audio-out` usa `alsa 0.12 → alsa-sys 0.6`. O Cargo só aceita um
`links = "alsa"` por build: **não compila junto** (achado verificado com
`cargo check`, ver o design). A crate usa o core **sem `audio-output`**.

A outra saída cogitada — alinhar o `alsa` do `audio-out` com o do cpal
(0.11) — mexe no motor de música inteiro por causa do spike; ficou como
plano B no design.

## O que o core entrega sem `audio-output`

Lendo `audio/output.rs`, `audio/clock.rs` e `player/audio_thread.rs` do
`alhazen-core 0.9.2`:

- `PlayerConfig::audio_output` aceita `AudioOutputConfig::Null(Arc<NullOutput>)`,
  público e feito para isso ("tests, offline use"): quem chama cria com
  `NullOutput::new(taxa, canais)` e puxa o PCM com `pull(frames)` (f32
  intercalado) ou `render_realtime` (com interpolação do relógio).
- O fio de áudio do core decodifica, remixa para os canais pedidos e
  reamostra para a taxa pedida (`Resampler`, que segue troca de taxa da
  fonte sozinho). O que sai do `pull` já está no formato pedido.
- Com saída `Null`, o relógio mestre continua sendo o de áudio
  (`AudioClock`): vídeo e áudio andam sincronizados como com dispositivo.
  **Detalhe que manda no desenho:** o relógio conta o puxado como ouvido
  na hora (`pull` publica a âncora com `len = 0`). Quem puxa tem que
  puxar em **ritmo real** — puxar sem pausa adianta o vídeo além do som —
  e pausado o `pull` devolve silêncio sem consumir nada (o relógio congela
  sozinho).
- `Player::set_volume` continua valendo: o ganho entra no `pull`
  (`Renderer` aplica `volume.effective()` nas amostras).
- Sem trilha de áudio (ou com decode dela falhando), o core avisa com
  `Warning` e o vídeo anda no relógio de parede (`SystemClock`).

O `PlayerConfig::clock` externo só vale quando o áudio **não** é o mestre,
então não serve para este desenho: aqui o áudio manda no tempo, e o nosso
lado só acompanha o ritmo do `pull`.

## O desenho: bomba de 10 ms

`Clip::open_com_saida(fonte, saida)` liga uma thread (`clip-audio`) que, em
loop, puxa 480 frames (10 ms a 48 kHz) do `NullOutput`, converte f32→S16LE
e escreve no `Box<dyn Output>` do `audio-out`, dormindo o resto dos 10 ms.
O formato pedido ao core é 48 kHz estéreo — o chão comum das placas — e a
bomba abre a saída com `StreamParams::new(48_000, 2, S16Le)`.

- `Clip::open` (sem saída) liga a mesma bomba puxando e descartando: sem
  puxar, o vídeo de mídia com áudio nem anda.
- Falha no `start`/`write` emudece o clipe sem parar o vídeo; o motivo
  fica em `Clip::audio_error`.
- O volume é o do `Player` (entra no `pull`); a bomba não chama
  `Output::set_volume`, para o ganho não entrar duas vezes.

## Limites conhecidos (fora do spike)

- MP3: a crate liga `native-aac`, mas não `native-mp3` (o `rusty_mp3`
  não está no cache offline). MP3 hoje cai no aviso "audio track not
  played" e o vídeo segue sem som. Ligar a feature quando houver rede
  resolve.
- Pausa do dispositivo: pausado, a bomba escreve silêncio em vez de
  chamar `Output::pause` (o `FakeOutput` recusaria `write` pausado; o
  ALSA real aceitaria dormir). Propagar pausa/resume é follow-up.
- Ritmo por `sleep`: a bomba dorme 10 ms por puxada em vez de seguir o
  relógio do dispositivo. Basta para o spike; o gate mede drift A/V < 80 ms
  no clipe real e diz se precisa de mais.
