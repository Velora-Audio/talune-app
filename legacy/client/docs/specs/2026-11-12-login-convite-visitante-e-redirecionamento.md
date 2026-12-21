# Login: convite sem erro, visitante e redirecionamento (2026-11-12)

Data: 2026-11-12. Repo: `talune-client`. Wire: 1.23, sem bump. Nenhuma mudança
em core, protocolo ou shell.

## 1. Objetivo

Sessão nova (nunca logada) abre a Música como convite de login, nunca como tela
de erro; o conteúdo de visitante aparece quando o core o entrega, sempre com o
convite junto; e, ao terminar o login, a UI vai para a Música, de qualquer rota.

## 2. Causas

| # | Sintoma | Causa |
| --- | --- | --- |
| 1 | Primeiro login abre em erro | A rota inicial é a Home. Sem sessão ela pede `catalog.home` como visitante. Sem credencial de serviço no core (`Catalog::guest_available` falso, sem `client_secret`), o core responde `unauthorized` ("sessão necessária"). A Home tratava todo erro igual e desenhava `Falha` com `role="alert"`. O status de auth não é a causa: `auth_status` que falha é engolido (`App.svelte`, `Auth.svelte`) e o store nasce `logada = false`. |
| 2 | Visitante sem conteúdo ou sem convite | Com credencial de serviço a Home já mostra as três abas e os trilhos públicos. O convite, porém, só nascia de uma seção com `requiresSession`, e o core nunca a fabrica (spec `catalog-guest` §3: "seção pessoal ausente é omitida"). A página real de visitante traz só trilhos públicos, então o visitante via conteúdo sem nenhum caminho para entrar. Sem a credencial, `unauthorized` caía no erro cru em vez de convite. |
| 3 | Fica parado em `/auth` | Nada reagia ao fim do login. O shell não reemite `auth.changed`; o sinal que a UI tem é o `AuthStatus.signedIn` devolvido por `auth_complete`, `auth_complete_colado` e `auth_autorizar_embutido`. |
| 4 | Pós-login não volta sempre à Música | `destinoAposLogin` só devolvia `/` quando a rota era `/auth` e `null` nas demais, então quem concluía fora de `/auth` ficava onde estava. |

## 3. Mudança de UI

- `Home.svelte`: `EstadoHome.exigeLogin`. `catalog_home` com `code ===
  'unauthorized'` zera `erro` e `offline`, liga `exigeLogin` e desenha o convite
  "Entre para ouvir" com `href="#/auth"`, mantendo as três abas. Qualquer outro
  código (`engine_unavailable`, `internal`, …) segue como `Falha` com tentar de
  novo. Todo carregamento zera `exigeLogin`. Vale também para sessão que expira
  durante o uso.
- `Home.svelte`, visitante com página: o convite é o snippet `conviteDeLogin`.
  Seção com `requiresSession` mantém o convite "Sua conta abre esta seção".
  Sem seção travada, `!logada` e `pagina.audience === 'guest'` (campo do core,
  não inferência) mostram "Entre para ouvir" depois dos trilhos. Há sempre um
  único convite na página. Com sessão não há convite, mesmo que a página
  de visitante ainda esteja em trânsito.
- `sessaoAuth.svelte.ts`: `concluirLogin(status)` aplica o status e, só com
  `signedIn`, soma `entradas`. `aplicar` continua sendo a leitura do status da
  partida e não conta como entrada, então abrir o app já logado não redireciona.
- `Auth.svelte`: os três caminhos que concluem o login usam `concluirLogin`; a
  leitura do status na abertura continua em `aplicar`.
- `src/lib/router/aposLogin.ts`: `destinoAposLogin()` devolve sempre `/`;
  `irAposLogin(ir)` navega para ele.
- `App.svelte`: efeito sobre `sessaoAuth.entradas` (ignora `0`) chama
  `irAposLogin` com `push`. Vai para `#/` de qualquer rota.
- `Settings.svelte` não conclui login: o único caminho de entrada é o link
  `#/auth` ("Entrar com TIDAL"), que passa por `Auth.svelte` e, portanto, por
  `concluirLogin`. Travado em `settings.test.ts`.

## 4. Conteúdo de visitante depende do segredo no engine

O conteúdo de visitante (trilhos públicos antes do login) só existe quando o
engine em execução tem `TIDAL_CLIENT_SECRET` (`Config::from_env`, `talune-core`
`config.rs`; `Catalog::guest_available()` é `client_secret.is_some()`). Sem ele,
`catalog.*` sem sessão responde `unauthorized` e não há trilho público. A UI
mostra então só o convite, sem inventar conteúdo.

Isso é pendência de configuração do engine, não de UI: o dono precisa fornecer
o segredo ao processo do engine (`MacEngine` no macOS, `taluned-win` no
Windows) para o primeiro start deslogado mostrar trilhos.

## 5. Fora do escopo

- Ponte de `auth.changed` no shell: sem ela, login concluído fora desta UI não
  redireciona. Mudança de shell e de contrato, adiada.
- `Settings.svelte` `sair()` atualiza só o estado local da tela e não chama
  `sessaoAuth.encerrar`/`aplicar`; encerrar a sessão por Configurações deixa
  `sessaoAuth.logada` verdadeiro até o próximo `auth_status`. Fora desta fatia.
- Busca, Detalhe, Ver tudo e Discografia sem sessão seguem com o tratamento
  próprio de cada tela.

## 6. Verificação

- `src/routes/Home.convidado.test.ts`: `unauthorized` vira convite, sem
  `role="alert"`; `engine_unavailable` e `internal` seguem erro; página real de
  visitante (três trilhos no formato do contrato, sem seção travada) mostra os
  trilhos e um único convite; com seção travada o convite é o da seção; sessão
  iniciada não mostra convite; novo carregamento limpa o convite.
- `src/lib/ipc/sessaoAuth.test.ts` e `src/lib/router/aposLogin.test.ts`: entrada
  só com `signedIn`; destino sempre `/`.
- `src/routes/auth.test.ts`, `src/routes/settings.test.ts` e `src/App.test.ts`:
  fiação dos três caminhos, ausência de login próprio nas Configurações e efeito
  sem `router.location`.
- Manual, no app real: sessão nova abre a Música com o convite (sem segredo) ou
  com trilhos e convite (com `TIDAL_CLIENT_SECRET` no engine); Entrar com TIDAL
  leva a `/auth`; concluir o login volta para a Música, inclusive se `/auth` foi
  aberta a partir de `/settings/conta`; logado em `/library`, abrir o app não
  redireciona.
