# Validação S5 CoreAudio em macOS 13+ real (Task 10)

Data: 2026-11-05. Branch: `feat/TAURI-SVELTE-mac-s5`. Escopo: só `docs/` +
`scripts/`; nenhum código de produção. Validação exige macOS real e ainda não
rodou — este runbook é o procedimento que o dono executa no Mac.

Referência de código (leitura, sem alteração):

- `apple/apple-audio/src/coreaudio.rs` — `CoreAudioOutput::open`,
  `CoreAudioFactory`, `underruns()`, `is_alive()`, hog com `Fallback` declarado.
- `apple/apple-audio/src/format.rs` — `select_physical`, `is_bit_perfect`.
- `interface/src/lib.rs` — `PcmFormat`, `OutputMode`, `Fallback`,
  `FallbackReason`, `Output`, `OutputFactory`.

## 0. Pré-requisitos (5 min)

- Mac com macOS 13 ou superior, saída de áudio funcional (alto-falante
  interno basta para shared; hog/exclusive pede device físico).
- Xcode Command Line Tools e toolchain Rust estável instaladas.
- Repo clonado nesta branch, sem modificação local:

```bash
git status --short --branch
git log --oneline -1
sw_vers
uname -m
```

Medir: `sw_vers` (ProductVersion >= 13), `uname -m` (arm64 ou x86_64),
`git status` limpo. Se `status` não estiver limpo, parar e limpar antes.

## 1. Gate do workspace Apple (10 min)

Comandos exatos, executados na raiz do repo com o coletor:

```bash
./scripts/macos-s5-collect.sh ~/talune-s5-logs
```

O script cria `~/talune-s5-logs/<timestamp>/` e registra, com `tee`:

1. Cabeçalho: `sw_vers`, `uname -m`, `sysctl hw.model`, `rustc -V`,
   `cargo -V`, `git rev-parse HEAD`, `system_profiler SPAudioDataType`.
2. `cd apple && cargo fmt --all --check`.
3. `cd apple && cargo build --release`.
4. `cd apple && cargo test` (inclui os 6 testes de `coreaudio.rs`, que só
   rodam em macOS, mais os 7 de `format.rs`).
5. `cd apple && cargo clippy --all-targets -- -D warnings`.

Medir: `fmt` ok, `build --release` ok, `test` com 13 testes verdes
(7 formato + 6 coreaudio), `clippy` sem warnings. Guardar o diretório de log
como pacote de evidência da fase.

Critério de falha: qualquer teste de `coreaudio.rs` vermelho aborta as fases
2–4; abrir issue com o log anexado.

## 2. Soak de 10 minutos in-process com WebView ocupado (15 min)

O repo não tem binário de soak (decisão de escopo: sem código de produção
nesta branch). O dono compila uma sonda descartável em `/tmp`, fora do repo,
sobre a API já publicada de `talune-audio-apple` + `talune-audio-interface`.

Criar `/tmp/s5soak/src/main.rs` (crate binário descartável com
`talune-audio-apple` e `talune-audio-interface` por `path` apontando para o
checkout desta branch). Lógica da sonda, sem segredo:

- `CoreAudioFactory.open(PcmFormat { sample_rate: 48000, channels: 2, bits: 16, valid_bits: 16 }, None, OutputMode::Shared)`.
- Gerar seno 440 Hz estéreo i16-LE e chamar `write` em loop por 600 s.
- A cada 30 s imprimir `t=<s> played_frames=<n> underruns=<n> alive=<bool> mode=<m> bit_perfect=<b>`.
- No fim, chamar `drain()` e imprimir totais.

Execução, com o WebView ocupado (abrir no Tauri/Safari um vídeo ou WebGL
pesado no mesmo Mac durante todo o soak):

```bash
cd /tmp/s5soak
cargo build --release
./scripts/macos-s5-collect.sh ~/talune-s5-logs -- ./target/release/s5soak
```

O modo `-- <comando>` do coletor envolve qualquer comando com cabeçalho e
`tee` com timestamp; o caminho do script deve ser ajustado se a sonda estiver
fora do checkout (usar caminho absoluto do repo).

Medir, a cada amostra de 30 s e no total:

- `played_frames` estritamente crescente, sem saltos para trás nem
  congelamento maior que 2 s (buffer interno = `BUFFER_SECONDS: 2`).
- `underruns` total ao fim; anotar valor. Ideal = 0; aceitar > 0 somente com
  causa registrada (ex.: troca de app no WebView no minuto X).
- `alive == true` durante os 600 s; `mode == Shared`; `bit_perfect == false`
  (shared nunca é bit-perfect — `is_bit_perfect` exige exclusive).
- Áudio audível contínuo, sem cliques atribuídos à sonda (separar de cliques
  do conteúdo do WebView).

Critério de falha: `played_frames` parado > 2 s, `alive == false`, ou erro
`Disconnected("device removido")` sem remoção física real.

## 3. Troca de device sem restart (10 min)

Com a sonda da fase 2 ainda no ar (ou reiniciada), executar sem encerrar o
processo:

1. Anotar `device_name()` inicial no log da sonda.
2. No app Ajustes / barra de menus, trocar a saída padrão (ex.: alto-falante
   interno → fone USB/Bluetooth e de volta).
3. Aguardar 30 s após cada troca; anotar hora da troca no terminal.
4. Observar `is_alive()` e `played_frames` nas amostras seguintes.

Comandos de apoio (nova janela do terminal, mesmo Mac):

```bash
system_profiler SPAudioDataType | tee ~/talune-s5-logs/swap-devices.txt
```

Medir:

- `is_alive()` após a troca; se `false`, `write` deve retornar
  `OutputError::Disconnected("device removido")` — esse é o comportamento
  esperado do `AliveListener`, não um bug.
- Se o device sumiu: a sonda registra `Disconnected`; reabrir com
  `CoreAudioFactory.open(..., Some("<uid-ou-nome-novo>"), ...)` deve voltar a
  tocar sem reiniciar o processo (reopen = nova `open` no mesmo processo).
- `device_id()`/`device_name()` após reopen refletem o novo device.

Critério de falha: processo precisa ser morto e relançado para voltar a
tocar; `device_uid` resolvido para device errado (comparar com
`system_profiler`).

## 4. Hog/exclusive com fallback declarado (10 min)

Duas subfases, com a sonda (variante `mode` parametrizável) ou repetindo a
sonda com `OutputMode::Exclusive`:

A. Hog livre — esperar `hogged == true`:

```bash
./scripts/macos-s5-collect.sh ~/talune-s5-logs -- /tmp/s5soak/target/release/s5soak --exclusive
```

Medir: `mode() == Exclusive`, `fallback() == None`,
`bit_perfect == (formato físico negociado == formato decodificado)`. Anotar
taxa real assumida pelo device (`set_device_sample_rate` pode mover o
hardware; confirmar em Ajustes > Áudio/MIDI).

B. Hog ocupado — segurar o device em outro app (ex.: abrir outro player em
exclusivo, ou rodar duas sondas `--exclusive` ao mesmo tempo; a segunda deve
perder o hog):

Medir na segunda instância: `mode() == Shared` (caiu para shared),
`fallback() == Some(Fallback { reason: DeviceBusy, .. })` com mensagem
`"device em uso exclusivo por outro processo"`. Se o formato físico não
existir no device: `reason == FormatUnsupported`. Nunca aceitar silêncio:
`mode() == Shared` com `fallback() == None` é bug — registrar como falha.

Critério de falha: hog recusado sem `Fallback`; `bit_perfect == true` em
`mode() == Shared`; device travado em hog após a sonda encerrar (o `Drop`
deve soltar via `stop_and_release`; verificar tocando qualquer som do
sistema após o teste).

## 5. Pacote de evidência

Ao fim, o diretório `~/talune-s5-logs/<timestamp>/` deve conter:

- `header.txt` — `sw_vers`, modelo, toolchain, `git rev-parse HEAD`.
- `gate.log` — fmt, build, test, clippy.
- `soak-*.log` — 20 amostras de 30 s + totais (`played_frames`, `underruns`).
- `swap-devices.txt` + horários das trocas.
- `exclusive-*.log` — modo final, `fallback`, `bit_perfect`.
- Anotações do dono: WebView usado na fase 2, devices envolvidos na fase 3,
  app que segurou o hog na fase 4B.

Sem segredo em nenhum log: nenhum token, JWT, `device_code` ou URL assinada
passa pela sonda nem pelo coletor (a sonda só gera seno local).

## Menor confiança

1. A sonda de soak não existe no repo (só descrita aqui); o loop de 600 s, o
   cálculo de `write` e a amostragem de `played_frames`/`underruns` nunca
   foram revisados nem executados — o ponto mais frágil é erro de
   aritmética de frames/bytes na sonda descartável, não no crate.
2. `take_hog`/`toggle_hog_mode` em macOS 13+ real nunca foi exercido após a
   migração de imports; a fase 4B (hog ocupado) é o segundo ponto frágil.
3. `AliveListener` contra remoção física de USB/Bluetooth não tem teste
   automatizado; a fase 3 depende de hardware que pode não existir no Mac do
   dono — nesse caso registrar "não executado, motivo" em vez de improvisar.
