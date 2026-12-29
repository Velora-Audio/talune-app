# Decisão: descodificação H.264 por VA-API (Task 8)

## Opções comparadas

- (a) FFI mínimo da libva à mão (`dlopen` de `libva.so.2`/`libva-drm.so.2`,
  só `vaGetDisplayDRM` + `vaInitialize` + `vaTerminate`), no mesmo padrão que
  o motor já usa para a OpenH264.
- (b) Crates `cros-codecs`/`cros-libva`: árvore de dependências nova e
  grande, ainda exige DRM + driver VA-API em tempo de execução, e nada
  disso se verifica sem GPU.
- (c) `libavcodec` com `hwaccel=vaapi` aberto em tempo de execução: exige o
  ffmpeg com VA-API instalado, superfície de símbolos enorme para ligar à
  mão e deriva de versões — o oposto de pequeno.

## Escolha

(a), no menor escopo que cumpre a restrição (sem dependência de ligação:
o build passa sem libva instalada). Nesta mudança entram a sonda, a
conversão pura `nv12_to_bgr` (BT.601 inteira, igual à do programa) e a
fachada `AnyDecoder::load_best()` (VA-API primeiro, OpenH264 de reserva).
A submissão de fatias H.264 ao hardware (parâmetros de imagem/fatia,
lista de referências, `vaDeriveImage`/`vaGetImage`) fica de fora de
propósito: sem GPU não há como verificar, e código de GPU não verificado
é pior que o caminho de programa já medido.

## Ativação

`VaapiDecoder::load()` só tenta a sonda com `TALUNE_VAAPI=1`. Por omissão
vale o programa em toda máquina, inclusive nas que têm libva + GPU — sem
regressão silenciosa (um `decode` de hardware não verificado que pede a
capa estática seria pior que a animação por programa). Quando houver GPU
para verificar, a submissão de fatias entra e a porta cai.

## O que não se verifica sem GPU (esta máquina não tem `/dev/dri` nem libva)

- `vaInitialize` contra um driver real (i915/radeonsi).
- Preenchimento dos buffers de imagem/fatia H.264 e referências entre quadros.
- Leitura NV12 (`vaDeriveImage`/`vaGetImage`) e tempos reais de `decode`.
- `flake.nix` não muda: a ausência é graciosa. Para verificar no futuro,
  a shell vai precisar de libva + libva-drm no caminho de bibliotecas.

## Atualização (Task 9, 2026-12-28)

A submissão de fatias entrou (`crates/engine/src/h264_vaapi/`, com a
sintaxe H.264 pura em `bitstream`/`dpb`): a porta `TALUNE_VAAPI=1` caiu e
o hardware é tentado primeiro, com `TALUNE_VAAPI=0` de kill switch e queda
permanente para o programa na primeira falha. Verificação exigida antes do
merge: `vaapi_equivale_ao_software` numa máquina com GPU (compara as 3
fixtures quadro a quadro, MAD < 4.0).
