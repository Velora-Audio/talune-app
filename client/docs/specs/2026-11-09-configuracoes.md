# Configurações: hierarquia, busca e componentes

Data: 2026-11-09. Status: implementado na branch `fix/settings-aparencia`,
base `release/v1`.

## Problema

A tela de Configurações misturava preferências locais de interface com
controles do contrato e não tinha busca nem endereço por seção. O usuário
precisava rolar a página inteira e a URL não identificava o grupo.

## Hierarquia

Ids estáveis seguem `secao.grupo.item`:

| Seção | Itens | Contrato |
| --- | --- | --- |
| Conta | perfil, sair | `auth.status`, `auth.logout` |
| Áudio › Qualidade | nível | `quality.set`, `hello.qualities` |
| Áudio › Saída | dispositivo, exclusivo, trava de volume, fallback | `devices.list`, `device.select`, `exclusive.set`, `status` e evento `output.fallback` |
| Capas | animadas | `cover.animated` (a capa usa sempre a qualidade máxima) |
| Capas › Armazenamento | orçamento, uso, limpar | oculto até a wire 1.19 |
| Aparência | transparência, modo do tocador | preferência local do cliente (`efeitos`, `modoTocador`) |
| Sobre | versão | `client_info` |

Reprodução, equalizador, conteúdo, janela, downloads, atualizações e rede não
têm campo no contrato atual. Ficam ocultos, sem valor inventado (R8).

Aparência é exceção e não fica oculta: o ADR 0005 manda para o cliente o que é
só aparência, foco, gesto, layout ou animação. Transparência
(`talune.efeitos-transparencia`) e modo do tocador (`talune.modo-tocador`) são
preferências locais já consumidas pelo shell e pela barra, persistidas em
`localStorage`. Não simulam campo de contrato, não passam pelo core e não
viram configuração de domínio sem método no wire.

A qualidade da capa não é configurável na tela: o cliente usa sempre a
resolução máxima. O controle de `cover.quality` saiu da UI e do store; o
comando `cover_quality_get`/`cover_quality_set` continua no shell, sem chamador,
porque o core ainda aceita a chave e ela está depreciada na wire 1.19.

## Busca

Cada item registra `{ id, titulo, descricao, secao, palavras }`. A busca casa
id, título, descrição, nome da seção e palavras, sem caixa e sem acento. Seção
sem item visível desaparece. Zero resultado mostra estado vazio com ação para
limpar o campo. Não existe "Apply" global: cada controle envia uma intenção e
exibe o que o core devolve (R1, R4).

## Deep link

`#/settings/<secao>` aceita o id da seção (`conta`, `audio`, `capas`,
`aparencia`, `sobre`) ou o id de um item (`audio.qualidade`,
`aparencia.transparencia`, `aparencia.tocador`, `capas.animadas`,
`sobre.versao`). A tela rola até a âncora e marca o item da navegação lateral.

## Componentes

- `SettingsSection`: `section[aria-labelledby]` com âncora e foco.
- `SettingRow`: `role=group`; `disponivel === null` mostra esqueleto,
  `false` mostra nota e esconde o controle; erro em `role=alert`.
- `SettingToggle`: `role=switch`, `aria-checked`, `aria-busy` durante o envio
  e reversão visual quando o core recusa.
- `SettingSegmented`: `radiogroup` com tabindex itinerante e setas, Home e End.
- `SettingSelect`: `select` nativo com `label`.
- `SettingSlider`: `aria-valuetext` com unidade; `input` só visual, `change`
  envia a intenção.
- `DeviceList`: seletor, recarregar, fallback e estados de carregando, erro e
  vazio.
- `DangerAction`: diálogo com foco no Cancelar, Esc e retorno de foco.
- `SettingsSearch`: campo de busca com `/`, Esc limpa e botão de limpar.

## Layout

Coluna de leitura de até 50ch, navegação lateral que quebra para o topo em
largura estreita e busca fixa no topo. O layout não introduz breakpoint novo
enquanto o `talune-design` não entregar o token.

## Fora desta entrega

- Reprodução (normalização, crossfade, gapless, autoplay, buffer, resampler).
- Equalizador, conteúdo explícito e IA.
- Armazenamento de capas, enquanto a wire 1.19 estiver em rascunho.
- Tema claro, janela, downloads, atualizações e rede.
