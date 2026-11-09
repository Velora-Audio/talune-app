# Configurações: arquitetura de informação e componentes

Origem: análise do Muse Spark 1.3 em 2026-11-09 sobre o tidalfast (MIT, só
leitura), os mocks de `labs/TAURI-SVELTE-LABS/UI-MOCKS` e o contrato atual.
Mocks e tidalfast são base, não canônicos. Vale o contrato e o ADR 0005 (R8:
campo ausente esconde ou desabilita, nunca simula).

## Hierarquia (`#/settings/<secao>/<grupo>`, id `secao.grupo.item`)

| Seção | Itens | Status no contrato |
| --- | --- | --- |
| Conta | perfil, sair (`auth.logout`) | real |
| Áudio › Qualidade | nível (`quality.set`, `hello.qualities`) | real |
| Áudio › Saída | dispositivo (`devices.list`, `device.select`), exclusivo (`exclusive.set`), nota de trava (`volume_lock_reason`), fallback (`output.fallback`) | real, falta UI |
| Áudio › Reprodução | normalização, crossfade, gapless, autoplay, buffer, resampler | precisa de core/protocol; oculto |
| Áudio › Equalizador | tudo | fora da v1; oculto |
| Capas | qualidade (`cover.quality`), animadas (`cover.animated`) | real |
| Capas › Armazenamento | orçamento, uso, limpar | wire 1.19 em rascunho (`talune-protocol/docs/specs/2026-11-09-v1-19-cover-cache.md`); oculto até lá |
| Conteúdo | explícito, IA | precisa de regra no core; oculto |
| Aparência, Janela, Downloads, Atualizações, Rede | tudo | oculto até contrato |
| Sobre | versão (`client_info`) | real |

## Busca nas configurações

Modelo do tidalfast (`ui/settings.rs:17-99`): cada item registra
`{ id, titulo, descricao, palavras, disponivel }`; a busca casa id, título,
descrição, palavras e nome da seção, sem caixa; seção sem item visível some;
grupo avançado abre sozinho ao filtrar; zero resultado mostra estado vazio.
Diferença do Talune: sem "Apply" global; cada item é intenção → confirmação
do core (R1, R4). `disponivel = capability do hello && chave existe && alvo`.

## Componentes

- `SettingsSection` (`section[aria-labelledby]`, âncora).
- `SettingRow` (`role=group`, skeleton com `disponivel === null`, nota quando
  `false`, erro em `role=alert`).
- `SettingToggle` (`role=switch`, `aria-checked`, `aria-busy` enquanto envia,
  reverte sem eco do core).
- `SettingSegmented` (`radiogroup` com tabindex itinerante e setas).
- `SettingSelect` (`select` nativo).
- `SettingSlider` (`aria-valuetext` com unidade; `input` só visual, `change`
  envia intenção).
- `DeviceList` (select + recarregar + linha de fallback).
- `DangerAction` (diálogo do mock `dialogo.html`: foco no Cancelar, Esc fecha,
  foco volta ao gatilho).
- `SettingsSearch` (mock `campo-busca.html`, vazio de `estados.html`).

## Layout

Desktop: navegação lateral de seções + coluna de até 50rem. Até 64rem: âncoras
no topo com scrollspy. Até 34rem: select de seção. Busca fixa no topo.
`modoTocador` e `efeitos` em `localStorage` não viram preferência persistida
sem passar pelo core.

## Ordem de entrega

1. Componentes base + reorganização das seções reais (sem contrato novo).
2. Áudio › Saída (dispositivo, exclusivo): contrato já existe.
3. Capas › Armazenamento após a wire 1.19.
4. Reprodução e Conteúdo após contrato.
