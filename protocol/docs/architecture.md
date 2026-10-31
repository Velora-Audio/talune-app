# Arquitetura do contrato

## 1. Objetivo

Permitir que o core evolua sem reescrever UI e que a UI evolua sem duplicar
regra de negócio.

## 2. Envelope

```
Hello    handshake e capabilities
Request  id + method + params
Response id + result | error
Event    method + params
```

O servidor fala primeiro. O cliente responde com hello. Só depois requests são
aceitos.

## 3. Fronteiras

| Transporte | Onde | Implementação |
| --- | --- | --- |
| IPC | Windows | named pipe `\\.\pipe\talune-<SID do usuário>` |
| IPC | Linux | Unix socket `$XDG_RUNTIME_DIR/talune-<uid>.sock` |
| FFI | macOS, iOS e Android | UniFFI, core embutido no app |

A semântica é a mesma. O transporte não muda o contrato.

## 4. Responsabilidades

- `talune-protocol`: tipos, schema, fixtures e regras de compatibilidade.
- `talune-core`: implementa o contrato.
- App: consome o contrato e implementa apenas o que é da plataforma.

## 5. O que não cruza

- Token, JWT e URL assinada.
- Credencial de serviço do catálogo (`client_credentials`): é detalhe do core.
- Bytes de imagem: o contrato leva `image_id` e um template público; o cliente
  baixa pela pilha da plataforma.
- Handle de janela, device de áudio e tipo de UI.
- Stack trace. Erro tem código estável e mensagem curta.

## 6. Evolução

`major.minor`. Minor adiciona. Major quebra. Capabilities informam o que o
servidor implementa. Cliente consulta e degrada.
