# Transporte IPC

Usado pelo app Windows e pelo engine no mesmo repositório.

| Item | Valor |
| --- | --- |
| Windows | named pipe `\\.\pipe\talune` |
| macOS/Linux | `$XDG_RUNTIME_DIR/talune.sock` |
| Framing | JSON Lines |
| Frame máximo | 8 MiB |

## Regras

- Um daemon por usuário; lock de instância.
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
