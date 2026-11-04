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
| IPC | Windows | named pipe `\\.\pipe\talune-<SID do usuário>`; servidor em `talune-audio`, cliente em `talune-engine-pipe` |
| IPC | Linux | Unix socket `$XDG_RUNTIME_DIR/talune-<uid>.sock`; só o contrato, não é alvo do programa 0.1 |
| in-process | macOS, iOS, Android e Android TV | core linkado no processo atrás do plugin Tauri; despacho em `talune-engine-dispatch` e root no `talune-client` |

A semântica é a mesma. O transporte não muda o contrato nem o wire. A decisão
de contrato único com transporte por plataforma está na ADR 0016 do core
(`talune-core/docs/adr/0016-transport-per-platform.md`), emendada pelo ADR 0004
da raiz para o mobile:

- IPC serve o Windows, com engine em processo separado; o áudio não depende da
  janela da UI e o engine sobrevive ao fechamento da UI.
- O mobile roda o core no processo atrás do plugin Tauri do `talune-client`,
  com o mesmo despacho. Não há FFI nem UniFFI.
- A conformidade entre os transportes é provada pelos mesmos fixtures do
  protocolo, não por compartilhar tipo de wire.

Estado nesta data: o Windows tem transporte IPC ligado; o Linux tem só o
contrato; macOS, iOS, Android e Android TV terão o core no processo quando o
`talune-client` entrar. O wire v1.12 não muda por causa do transporte.

## 4. Responsabilidades

- `talune-protocol`: tipos, schema, fixtures e regras de compatibilidade.
- `talune-core`: implementa o domínio, o transporte do engine
  (`talune-engine-pipe`) e o despacho de método (`talune-engine-dispatch`,
  planejado).
- `talune-audio`: serve o pipe do engine e implementa o áudio nativo.
- `talune-client`: shell Tauri, UI Svelte, composition root do engine e áudio
  nativo de mobile.
- `talune-windows`, `talune-apple` e `talune-android`: arquivados; referência de
  comportamento, sem feature nova.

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
