# Transporte IPC

Usado pelos desktops com engine em processo separado: Windows e Linux. macOS
usa FFI com o core embutido, como iOS.

| Item | Valor |
| --- | --- |
| Windows | named pipe `\\.\pipe\talune-<SID do usuário>` |
| Linux | `$XDG_RUNTIME_DIR/talune-<uid>.sock` |
| Framing | JSON Lines |
| Frame máximo | 8 MiB |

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

## Testes de contrato

1. Hello e `ping`.
2. Major incompatível.
3. Frame acima de 8 MiB.
4. Método inválido.
5. Engine encerrado no meio do request.
