# Transporte IPC

Usado pelo Windows, com engine em processo separado. O Linux tem o contrato
definido, mas não é alvo do programa 0.1. macOS, iOS, Android e Android TV rodam
o core no processo atrás do plugin Tauri do `talune-client`, sem FFI. A decisão
de contrato único com transporte por plataforma está na ADR 0016 do core
(`talune-core/docs/adr/0016-transport-per-platform.md`), emendada pelo ADR 0004
da raiz para o mobile. O registro histórico da ponte FFI está em
[transport-ffi.md](transport-ffi.md).

| Item | Valor |
| --- | --- |
| Windows | named pipe `\\.\pipe\talune-<SID do usuário>` |
| Linux | `$XDG_RUNTIME_DIR/talune-<uid>.sock` |
| Framing | JSON Lines |
| Frame máximo | 8 MiB |

O Windows tem engine separado porque o áudio e o ciclo de vida do desktop não
podem depender da janela da UI. O Linux tem o contrato definido; não há engine
nem cliente no workspace nesta data.

O Windows deriva o sufixo do token do processo (`OpenProcessToken` +
`ConvertSidToStringSidW`), saneado para `[A-Za-z0-9-]`. Base em ADR 0005 do
Windows: DACL restrita ao usuário e `PIPE_REJECT_REMOTE_CLIENTS`. Cliente
deriva o mesmo SID; não existe nome fixo global.

## Regras

- Um daemon por usuário; lock de instância.
- O nome do transporte inclui o usuário; locks e pipes não cruzam usuários.
- O servidor fala primeiro.
- Cliente com major incompatível recebe erro e conexão encerrada.
- Matar o engine encerra clientes.
- Áudio nunca atravessa o IPC.
- Token nunca atravessa o IPC.
- O transporte não altera o wire: auth e catálogo têm a mesma semântica e os
  mesmos campos do transporte in-process.
- O engine só anuncia `auth`/`auth.device` e `catalog.browse`/`catalog.guest`
  quando atende aos métodos de fato.

## Testes de contrato

1. Hello e `ping`.
2. Major incompatível.
3. Frame acima de 8 MiB.
4. Método inválido.
5. Engine encerrado no meio do request.
