# Qual GPU o app usa

O Talune renderiza pela GPU via wgpu (Vulkan no Linux). Em cada início, o
toolkit registra no log quais adaptadores encontrou e qual escolheu —
procure no stderr por `Selected GPU` (alvo `gpui_wgpu::wgpu_context`,
ligado no filtro padrão). Para mais detalhe: `RUST_LOG=info`.

## Escolha e retry

A ordem é a do wgpu: discreta antes da integrada, com teste real de
superfície por adaptador. Por padrão o app pede a dedicada com
`DRI_PRIME=1` (Ajustes mostram o estado; `prefer_discrete_gpu` no
`settings.json`), sem nunca sobrescrever um `DRI_PRIME` que o usuário
já definiu.

Se a primeira abertura da janela falhar com o `DRI_PRIME` aplicado (no
Wayland híbrido a superfície da discreta pode falhar porque o compositor
roda na integrada), o app remove o `DRI_PRIME` e tenta **uma** vez de
novo — caindo na integrada — e a página Ajustes mostra o aviso
"GPU dedicada indisponível; usando a GPU padrão."

## Forçar manualmente

- `ZED_DEVICE_ID=<hex>`: id do adaptador da lista `Found ... GPU adapter(s)`.
- `DRI_PRIME=1 ./talune` ou `prime-run ./talune` numa sessão X11.
- `VK_ICD_FILENAMES` com o JSON do ICD da GPU desejada.

## Página Ajustes

Sidebar → Ajustes mostra a GPU configurada (`automática (DRI_PRIME=1)`
ou `padrão do sistema`), o estado da aceleração dedicada e o idioma.
A GPU efetivamente usada sai no log (`Selected GPU adapter`).
