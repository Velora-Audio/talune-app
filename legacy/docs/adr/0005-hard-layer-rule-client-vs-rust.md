# ADR 0005 — Regra dura de camada: o que vive no cliente e o que vive no Rust

Status: aceito em 2026-11-05.

Complementa os ADRs 0001 a 0004 e a seção 8 do `AGENTS.md` do `talune-core`
("Regra no core, encenação no cliente"). Nenhum deles é revogado. Este ADR
transforma o princípio em regra verificável, com um teste de decisão e regras
numeradas que um revisor pode citar.

## Contexto

O produto tem um cliente só, Svelte 5 sobre Tauri 2, nos cinco alvos. Sem um
segundo cliente para discordar, o risco é a regra de produto escorregar do core
para a UI. O desenho da barra do player expôs o risco em pontos concretos:

- `track` e `lyrics` voltam crus do despacho; o cliente teria de interpretar
  JSON do engine para exibir título e artista, o que é normalização no cliente.
- `bit_perfect` do WASAPI vale `mode == Exclusive`
  (`talune-audio/windows/sidecar/src/win.rs:374-376`), sem comparar formato; um
  selo derivado disso na UI mostraria uma verdade falsa.
- A regra do `previous` (reinicia a faixa se a posição passa de 3 s) existia no
  cliente Windows anterior e não existe no core.
- O repeat existia só como estado local do cliente anterior; o wire não tem
  `repeat.set`.

O mesmo vale em desktop, celular e TV. Regra reescrita por alvo diverge.

## Decisão

### Teste de decisão

Aplicar nesta ordem; a primeira resposta "sim" decide.

1. A regra continuaria valendo se a UI deixasse de ser Svelte? Então é do core,
   em Rust.
2. Chama API de sistema operacional (áudio, cofre, dispositivo)? Então é do
   `talune-audio`.
3. É só aparência, foco, gesto, layout ou animação? Então é do cliente.

### Quem faz o quê

| Camada | Pode | Nunca |
| --- | --- | --- |
| Cliente (Svelte) | desenho, layout, foco e D-pad, gesto, estado efêmero de UI (aberto ou fechado, valor arrastado), interpolação visual do ponteiro, formatação de texto e i18n, throttle de envio | decidir regra, inferir campo, ser fonte de verdade |
| Shell Tauri (Rust do cliente) | traduzir comando Tauri para método do wire, aplicar a fronteira de segredo, repassar eventos | `match` de domínio, combinar chamadas para criar regra, manter estado de domínio |
| `talune-core` | fila, ordem e shuffle, repeat, `previous` e `next`, fim de faixa, volume efetivo e trava, decisão de qualidade e bit-perfect, normalização de metadados, persistência, auth | UI, janela, API de SO |
| `talune-protocol` | nomes, tipos, versão, fixtures | qualquer lógica |
| `talune-audio` | só o que toca o SO | catálogo, auth, fila, UI |
| `talune-design` | token, tipografia, asset | código de produto |

### Regras duras

Violar uma regra bloqueia o PR.

- **R1.** A UI não decide. Ela envia uma intenção e exibe o que o core devolve.
  Um `if` sobre regra de produto na UI vai para o core.
- **R2.** A UI não infere campo. Dado derivado de que a UI precisa chega do core
  estruturado e tipado (por exemplo um `kind`); a UI só mapeia para texto e i18n.
- **R3.** A verdade mora no core. O que sobrevive a fechar o app, ou vale em
  outro dispositivo, não tem a UI como fonte de verdade.
- **R4.** Otimismo é só visual e tem prazo. Valor otimista (seek, volume) expira
  na confirmação ou por timeout e nunca é persistido.
- **R5.** Um comando Tauri é uma intenção do usuário, mapeada 1:1 para um método
  do wire.
- **R6.** Se a regra precisaria ser reescrita para TV, mobile ou outra UI, ela é
  do core.
- **R7.** Na dúvida, vai para o Rust. Mover regra do core para o cliente é
  proibido; o inverso exige spec.
- **R8.** Contrato primeiro. Se o campo não existe, o controle aparece
  desabilitado e nunca simulado.

### Ordem de mudança

Continua a do ADR 0002: protocolo, core, áudio, design, cliente. O cliente não
abre feature que dependa de campo inexistente.

## Consequências

- A barra do player nasce com controles desabilitados onde falta contrato, em
  vez de regra provisória no Svelte.
- Metadados tipados, `repeat.set`, regra do `previous`, `output` e correção do
  `bit_perfect` entram como mudanças de contrato e de core antes do cliente.
- Revisão de PR ganha critério citável (`R1` a `R8`).
- Custo: features simples no cliente passam a exigir uma volta pelo contrato.

## Alternativas rejeitadas

- **Cliente decide regras triviais (repeat, previous, rótulos).** Rejeitada:
  triviais divergem por alvo e viram dívida no core.
- **Shell Tauri com lógica de composição.** Rejeitada: viola o ADR 0004 e a
  fronteira de segredo; o shell é tradutor.
- **Derivar o selo de qualidade na UI.** Rejeitada: a UI não conhece o formato
  negociado, e o `bit_perfect` atual não é prova.

## Gatilho de reversão

- Se a regra gerar atraso crônico em feature visual simples, reavaliar quais
  derivados podem ser entregues como campo pronto, nunca devolver decisão à UI.
- Se surgir segundo cliente com regras distintas por produto, abrir ADR novo.

## ADRs anteriores

| ADR | Efeito |
| --- | --- |
| 0001 — Cliente Svelte 5 com Tauri 2 | continua |
| 0002 — Topologia de repositórios | continua; este ADR detalha a fronteira cliente e Rust |
| 0003 — Wire e artefato | continua |
| 0004 — Despacho de domínio e composition root | continua; R5 reforça o papel do shell |
| `talune-core/AGENTS.md` seção 8 | continua; este ADR a torna verificável |
