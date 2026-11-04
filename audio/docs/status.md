# Status

Data: 2026-11-04. Fase: Onda 2A concluída; áudio nativo migrado, transporte
pendente na Onda 2B.

## Feito

- Repositório criado com branch `develop` e workspace Cargo na raiz.
- `talune-audio-interface` com `PcmFormat`, `DeviceInfo`, `OutputMode`,
  `Fallback`, `FallbackReason`, `OutputError`, `Output` e `OutputFactory`.
- `talune-audio-sidecar` com WASAPI shared/exclusive, seleção de dispositivo,
  bit-perfect, SID do usuário, DACL e criação do named pipe.
- `talune-audio-secret` com DPAPI, escrita atômica, `Secret` sem `Debug`,
  `SecretError` opaco e `SecretVault` em thread dedicada.
- `talune-audio-apple` com CoreAudio shared/hog, listener de device,
  negociação de formato físico e bit-perfect.
- 18 testes: 11 no workspace Windows e 7 no workspace Apple (os 7 do Apple rodam
  em Windows porque cobrem só `format.rs`).

## Gate

Executado em Windows, toolchain instalada `stable-x86_64-pc-windows-gnu`:

```text
cargo fmt --all --check                    ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 11 testes
```

No workspace `apple/`:

```text
cargo fmt --all --check                    ok
cargo clippy --all-targets -- -D warnings  ok
cargo test                                 ok, 7 testes
```

O módulo `coreaudio` não é compilado em Windows. O gate real do CoreAudio exige
macOS e ainda não foi executado nesta máquina.

## Bloqueios

- **Transporte**: cliente do pipe, framing, handshake, timeout, reconexão e
  supervisão continuam em `talune-windows` até a Onda 2B.
- **Sidecar**: não existe binário `taluned-win` neste repo. O loop do daemon e o
  despacho de domínio dependem do transporte e do núcleo.
- **Adapter**: `talune-player::Output` ainda não envolve
  `talune-audio-interface`; sem ele, o player não usa esta saída.
- **Apple**: CoreAudio não foi compilado em macOS após a migração de imports.
- **CI**: não existe workflow.
- **Keychain**: não existe código de Keychain em `talune-apple/native`, então
  nenhum cofre Apple foi migrado.

## Pendências

1. Criar `talune-engine-pipe` no `talune-core` e remover o transporte da fonte.
2. Remontar o sidecar Windows com o despacho de domínio no repo correto.
3. Implementar o adapter de `Output`/`OutputFactory` para o player.
4. Portar o adapter para o CoreAudio.
5. Rodar `cargo fmt`, `clippy` e `test` do workspace `apple/` em macOS.
6. Adicionar CI com matriz Windows e macOS.
7. Definir a primeira tag `vX.Y.Z` quando o sidecar voltar a tocar áudio.

## Regras de segurança

- `Secret` não implementa `Debug`, `Display` nem `Clone`.
- `SecretError` não carrega caminho, motivo de SO nem conteúdo do cofre.
- Toda operação de cofre passa pela thread do `SecretVault`.
- Nenhum token, JWT, `device_code` ou URL assinada em código, log ou doc.
