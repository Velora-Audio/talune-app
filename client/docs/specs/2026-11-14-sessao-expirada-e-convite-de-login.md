# Sessão expirada e convite de login em toda rota

Data: 2026-11-14. Alvo: `release/1.1.0`. Só UI; sem mudança de contrato, core, shell ou wire.

## 1. Causa raiz

Só Home e Feed convertiam `unauthorized` em convite de login. As demais rotas
mostravam falha técnica, esqueleto ou vazio quando o core respondia
`unauthorized`, nos três cenários: app inicia sem token, logout e sessão
expirada. Detalhes por rota:

- Explore tratava todo erro como falha; sem `exigeLogin`.
- A listagem da Coleção só olhava `colecaoSync.exigeLogin` (do `librarySync`),
  nunca o `unauthorized` do próprio `libraryQuery`.
- A hub mantinha carrosséis obsoletos com erro por grupo.
- Adições recentes, Histórico e Mixes não distinguiam `unauthorized`.
- A Busca com escopo `library` mostrava falha crua.
- A sessão expirada não derrubava `sessaoAuth`: barra e contagens seguiam de
  logado.

## 2. Mudança

- `RecentesAlbum` e `HistoricoCompleto` expõem `codigo` (`codigoDoErro`),
  sem inventar mensagem.
- A Coleção usa `sessaoHub.exigeLogin` (carrosséis) e `exigeLoginLista`
  (listagem); `App` chama `esvaziarHub()` ao sair.
- Explore, Mixes e busca (estado) usam `exigeLogin`.
- Cada rota desenha o convite com `#/auth` em vez de erro quando vazia, e um
  aviso com CTA quando há itens obsoletos na tela.
- `unauthorized` chama `sessaoAuth.encerrar()`: a UI exibe o que o core
  devolve, sem decidir sessão.
- Textos novos só em `mixes.convite.*` e
  `biblioteca.historico.convite.texto`, nos 3 dicionários.
- Login segue no device code de `/auth`, com volta para `#/`.

## 3. Fora de escopo

- Nenhum comando novo; nenhuma intenção combinada (R4/R5 do ADR 0005).
- `unsupported_method`/offline seguem falha com tentar de novo.
- Revalidação pró-ativa de sessão (poll de `auth.status`): só reage ao 401.

## 4. Verificação

Vermelho primeiro em `recentesAlbum.test.ts`, `historicoCompleto.test.ts`,
`LibraryHistorico.test.ts`, `LibraryRecentes.test.ts`, `Explore.test.ts`,
`Search.test.ts`, `Mixes.test.ts`, `Library.test.ts`, `Home.test.ts`,
`Feed.test.ts` e `App.test.ts`.

## 5. Pendências

- Validar no app real: boot sem token, logout e 401 com o app aberto.
- `Mixes.test.ts` não fechava o `describe` na release (parse quebrado);
  fechado neste item, sem mudança de produção.
