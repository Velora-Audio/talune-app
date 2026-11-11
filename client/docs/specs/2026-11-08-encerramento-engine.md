# Encerramento gracioso do engine no Windows

Data: 2026-11-08.

## Contexto

Ao fechar a janela do Talune, o sidecar `taluned-win` continuava vivo e a
música continuava tocando. Sem fechar o sidecar, não era possível reabrir: o
processo órfão mantinha a primeira instância do named pipe
(`\\.\pipe\talune-<SID>`) e todo engine novo morria com `Acesso negado`
(`0x80070005`) em `create_pipe` ao tentar abrir a instância primeira.

## Diagnóstico

1. O shell não supervisionava o sidecar: `talune-engine-pipe` expõe
   `supervisor::try_start` e `kill_spawned`, mas nada no shell chamava. Em dev
   (`dev-talune.ps1`) o sidecar sobe destacado antes do app; em produção o
   `externalBin` só empacota o binário.
2. No encerramento (`src-tauri/src/engine.rs::shutdown_engine`), o pedido `stop`
   com prazo de 500 ms acontecia, e o `stop_and_shutdown` enviava `stop`
   novamente pela conexão nova e esperava 1 s pela saída do processo do
   supervisor. Como o supervisor nunca tinha um filho, `kill_spawned` não
   matava nada. E o engine não saía por conta própria.
3. O loop principal do engine (`engine/src/root.rs::run`) só saía em `ctrl_c`;
   a desconexão de todas as sessões não era observada.

## Decisão

- **Pergunta do dono: "`SessionCommand::Shutdown` ou observar pipe fechar?" —
  resposta: observar pipe fechar.** `SessionCommand::Shutdown` é um comando de
  servidor para cliente: emite o evento `session.shutdown` pela sessão, e,
  quando o cliente já saiu, não há leitor para recebê-lo. A queda do leitor de
  cada sessão é detectada por `handle.is_closed()`; com zero sessões vivas
  depois de ao menos uma conexão, o engine para o player (`Player::stop`) e
  sai após uma janela de 3 s para reengatilho de reconexão. Nada novo no
  wire. Se um dia for preciso pedir encerramento explicitamente ao engine,
  isso é contrato novo no `talune-protocol` (método de encerramento + bump de
  minor) e no `talune-core`, sob responsabilidade do dono.
- **Shell dono do sidecar (produção/externalBin):** o shell sobe o engine via
  `talune_engine_pipe::try_start` quando o pipe não existe (`Offline`) ou o
  engine morreu (`Lost`), respeitando `TALUNE_NO_SPAWN=1`. No encerramento, o
  `stop_and_shutdown` existente passa a ter um filho real para matar.
- **Garantia de morte com o app:** no `setup`, o shell se autodesigna a um Job
  Object com `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  (`src-tauri/src/engine.rs::assign_windows_job`); qualquer filho spawnado
  pelo shell (sidecar em produção) morre mesmo com fecho abrupto, crash ou
  `taskkill` do app, porque o handle do job só fecha com o processo.
- **Caminho dev (sidecar destacado pelo script):** a mesma observação de pipe
  fechado encerra o engine em até ~3,25 s após a última sessão cair; a
  reprodução para no encerramento, incluindo `ctrl_c`.

## Sensibilidades

- A janela de 3 s evita matar o engine durante a nova tentativa de conexão do
  cliente (`backoff` inicial de 250 ms até 5 s); uma queda breve de conexão
  não interrompe a reprodução.
- O engine nasce desarmado: a decisão de sair vale só depois da primeira
  conexão, então o intervalo entre subir o sidecar e o app abrir (4 s no
  `dev-talune.ps1`) não encerra o engine.

## Verificação

Reprodução com o binário isolado: engine ouvindo, probe conecta e desconecta;
antes, o processo permanecia vivo indefinidamente e um engine novo no mesmo
pipe morria com `Acesso negado`; depois, o engine sai em 3,1 s e um engine
novo abre o pipe sem conflito. Gate completo: `npm ci`, `npm run build`,
`fmt --check`/`clippy -D warnings`/`test` em `src-tauri` (92 testes) e em
`engine` (13 testes), tudo verde.
