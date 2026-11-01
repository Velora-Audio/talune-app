# Transporte IPC

Usado pelos desktops com engine em processo separado: Windows e Linux. macOS,
iOS e Android usam FFI com o core embutido, como descrito em
[transport-ffi.md](transport-ffi.md). A decisão de contrato único com transporte
por plataforma está na ADR 0016 do core
(`talune-core/docs/adr/0016-transport-per-platform.md`).

| Item | Valor |
| --- | --- |
| Windows | named pipe `\\.\pipe\talune-<SID do usuário>` |
| Linux | `$XDG_RUNTIME_DIR/talune-<uid>.sock` |
| Framing | JSON Lines |
| Frame máximo | 8 MiB |

Windows e Linux têm engine separado porque o áudio e o ciclo de vida do desktop
não podem depender da janela da UI. Linux tem o contrato definido; não há engine
nem app no workspace nesta data.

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
  mesmos campos da FFI; a paridade está em [transport-ffi.md](transport-ffi.md).
- O engine só anuncia `auth`/`auth.device` e `catalog.browse`/`catalog.guest`
  quando atende aos métodos de fato.

## Testes de contrato

1. Hello e `ping`.
2. Major incompatível.
3. Frame acima de 8 MiB.
4. Método inválido.
5. Engine encerrado no meio do request.
