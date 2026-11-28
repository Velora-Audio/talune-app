# ADR 0001 — Shell Vite com Svelte 5 e roteamento por hash

Status: aceito em 2026-11-04.

Complementa o ADR 0001 da raiz (`docs/adr/0001-tauri-svelte-client-stack.md`),
que fixa Svelte 5 e Tauri 2. Este ADR registra a escolha do shell frontend e do
roteador, medida antes do scaffold.

## Contexto

A raiz decidiu Vite com Svelte 5 e `svelte-spa-router`, sem SvelteKit, mas a
biblioteca de roteamento foi escolhida sem medição. O scaffold não pode nascer
com um roteador cuja licença ou compatibilidade não foram verificadas.

## Verificação do `svelte-spa-router`

Medição de 2026-11-04. A licença foi lida no arquivo do pacote publicado, não no
metadado do registro.

| Item | Evidência |
| --- | --- |
| Versão publicada | `5.1.1` |
| Licença | MIT. `LICENSE.md` do tarball: "The MIT License", copyright 2019 Alessandro Segala |
| Compatibilidade com Svelte 5 | `peerDependencies.svelte` = `^5.0.0`; descrição "Router for SPAs using Svelte 5"; a 5.0.0 declara "require Svelte 5, remove stores in favor of new router object" |
| Última release | `5.1.1`, publicada em 2026-06-25 |
| Última atividade no repositório | push em 2026-10-22; 1.614 estrelas; 21 issues abertas |
| Dependência de runtime | `regexparam` 2.0.2, MIT |
| Transporte de rota | hash: `window.location.hash` e evento `hashchange`; sem `pushState` de caminho |
| Uso de history | `history.replaceState` apenas para estado de scroll e para `replace()` com destino de hash |

O roteador não depende do resolvedor de assets do Tauri. Fragmento de URL não
gera requisição de rede nem resolução de caminho, então o fallback do Tauri para
`index.html` não participa da navegação interna.

As origens dos cinco alvos foram confrontadas com o mecanismo:

| Alvo | Origem | Efeito no roteador |
| --- | --- | --- |
| Windows 11 | `http://tauri.localhost` | origem http normal; hash é navegação no mesmo documento |
| macOS 13+ | `tauri://localhost` | esquema customizado; hash não passa pelo protocol handler |
| iOS 16.4+ | `tauri://localhost` | idem |
| Android | `http://tauri.localhost` | idem Windows |
| Android TV | `http://tauri.localhost` | idem, com foco tratado pelo focus manager |

Risco assumido: a navegação por hash não foi medida em aparelho de TV nem em
WebView de iOS. O S8 é o spike que prova foco e tecla voltar; ele não prova a
navegação, que é a mesma em qualquer WebView compatível com HTML.

## Decisão

1. Vite 8 como build SPA, sem SvelteKit, sem SSR e sem Node no runtime.
2. Svelte 5 com runes e TypeScript estrito.
3. `svelte-spa-router` 5.1.1 como roteador, com versão fixa e tabela de rotas
   em `src/lib/router/routes.ts`.
4. Link interno por hash (`#/rota`). Deep link do sistema é traduzido para
   `push('/rota')` no handler nativo.
5. Focus manager próprio, por `data-focus-key`, com captura em `focusin` e
   restauração em `onRouteLoaded`.
6. CSS puro com tokens do `talune-design`. Sem Tailwind e sem CSS-in-JS.

## Consequências

Positivas:

- O artefato é estático e o Tauri embute `dist/` sem servidor.
- A origem do WebView deixa de importar para a navegação: hash não resolve
  caminho.
- O foco não é resetado pelo framework; o único reset é o do focus manager.
- A superfície de servidor do SvelteKit não existe no `dev` nem no build.

Negativas:

- Roteador de terceiro, mantido por uma pessoa. A versão fica fixa e o changelog
  é lido a cada upgrade.
- Sem convenção de pasta: a tabela precisa ficar em sincronia com `src/routes/`.
  Um teste de contrato cobre a divergência.
- Sem `load` por rota: cada tela trata `loading`, `empty` e `error`.
- Sem `+error.svelte`: erro de render usa `<svelte:boundary>` e tela própria
  quando houver tela.

## Alternativas rejeitadas

- SvelteKit com `adapter-static`: superfície de servidor que funciona no `dev` e
  não existe no build, churn do SvelteKit 3 e reset de foco e scroll na
  navegação interna.
- Roteador por history sobre `tauri://`: funciona pelo fallback, mas depende do
  resolvedor de assets e transforma um asset ausente em `index.html` com erro
  de MIME.
- Roteador próprio: sete telas rasas não pagam a manutenção de parsing,
  parâmetros e histórico.

## Gatilho de reversão

Se o `svelte-spa-router` ficar sem manutenção, quebrar em Svelte 5 ou não
sustentar o grafo de foco do S8, a troca é local: a tabela de rotas e o focus
manager são a única superfície. A camada Rust e o contrato não mudam.
