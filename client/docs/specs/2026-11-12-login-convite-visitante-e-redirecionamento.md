# Login: convite sem erro, visitante e redirecionamento (2026-11-12)

Data: 2026-11-12. Repo: `talune-client`. Wire: 1.23, sem bump. Nenhuma mudança
em core, protocolo ou shell.

## 1. Objetivo

Sessão nova (nunca logada) abre a Música como convite de login, nunca como tela
de erro; o conteúdo de visitante aparece quando o core o entrega; e, ao
terminar o login, a UI sai de `/auth` para a Música.

## 2. Causas

| # | Sintoma | Causa |
| --- | --- | --- |
| 1 | Primeiro login abre em erro | A rota inicial é a Home. Sem sessão ela pede `catalog.home` como visitante. Sem credencial de serviço no core (`Catalog::guest_available` falso, sem `client_secret`), o core responde `unauthorized` ("sessão necessária"). A Home tratava todo erro igual e desenhava `Falha` com `role="alert"`. O status de auth não é a causa: `auth_status` que falha é engolido (`App.svelte`, `Auth.svelte`) e o store nasce `logada = false`. |
| 2 | Visitante não funciona | Mesmo elo. Com credencial de serviço a Home já mostra as três abas e os trilhos públicos (seção `requires_session` vira convite); sem ela, `unauthorized` caía no erro cru em vez de convite. |
| 3 | Fica parado em `/auth` | Nada reagia ao fim do login. O shell não reemite `auth.changed`; o sinal que a UI tem é o `AuthStatus.signedIn` devolvido por `auth_complete`, `auth_complete_colado` e `auth_autorizar_embutido`. |

## 3. Mudança de UI

- `Home.svelte`: `EstadoHome.exigeLogin`. `catalog_home` com `code ===
  'unauthorized'` zera `erro` e `offline`, liga `exigeLogin` e desenha o convite
  "Entre para ouvir" com `href="#/auth"`, mantendo as três abas. Qualquer outro
  código (`engine_unavailable`, `internal`, …) segue como `Falha` com tentar de
  novo. Todo carregamento zera `exigeLogin`. Vale também para sessão que expira
  durante o uso.
- `sessaoAuth.svelte.ts`: `concluirLogin(status)` aplica o status e, só com
  `signedIn`, soma `entradas`. `aplicar` continua sendo a leitura do status da
  partida e não conta como entrada, então abrir o app já logado em `/auth` não
  redireciona.
- `Auth.svelte`: os três caminhos que concluem o login usam `concluirLogin`; a
  leitura do status na abertura continua em `aplicar`.
- `src/lib/router/aposLogin.ts`: `destinoAposLogin(rota)` devolve `/` para
  `/auth` e `null` para qualquer outra rota; `irAposLogin` navega só quando há
  destino.
- `App.svelte`: efeito sobre `sessaoAuth.entradas` chama `irAposLogin` com
  `router.location` e `push`. Em `/auth` vai para `#/`; numa rota de conteúdo
  fica onde está.

## 4. Fora do escopo

- Ponte de `auth.changed` no shell: sem ela, login concluído fora desta UI não
  redireciona. Mudança de shell e de contrato, adiada.
- Credencial de serviço (`client_secret`) no engine: é configuração do core. Sem
  ela a Home de visitante é só o convite.
- Busca, Detalhe, Ver tudo e Discografia sem sessão seguem com o tratamento
  próprio de cada tela.

## 5. Verificação

- `src/routes/Home.convidado.test.ts`: `unauthorized` vira convite, sem
  `role="alert"`; `engine_unavailable` e `internal` seguem erro; visitante com
  credencial mostra trilhos; novo carregamento limpa o convite.
- `src/lib/ipc/sessaoAuth.test.ts` e `src/lib/router/aposLogin.test.ts`: entrada
  só com `signedIn`; `/auth` vai para `/`, rotas de conteúdo ficam.
- `src/routes/auth.test.ts` e `src/App.test.ts`: fiação dos três caminhos e do
  efeito.
- Manual, no app real: sessão nova abre a Música com o convite; Entrar com TIDAL
  leva a `/auth`; concluir o login volta para a Música; logado em `/library`,
  nada muda.
