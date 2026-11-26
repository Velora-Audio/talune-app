# Dependências e licenças

Data: 2026-11-04. Licença lida no arquivo do pacote ou no manifesto, nunca
suposta.

## Regra

O produto proíbe GPL e AGPL no binário. Permissivo é aceito. MPL-2.0 é aceito
quando não exige abrir o código do produto; é dependência de build e de parsing
de HTML no shell. Nenhuma cláusula de opção copyleft foi exercida: onde o crate
oferece MIT ou LGPL, vale MIT.

## Frontend

Dependências de runtime, que entram no bundle:

| Pacote | Versão | Licença | Arquivo |
| --- | --- | --- | --- |
| `svelte` | 5.57.3 | MIT | `LICENSE.md` |
| `svelte-spa-router` | 5.1.1 | MIT | `LICENSE.md` |
| `regexparam` | 2.0.2 | MIT | `license` |
| `@tauri-apps/api` | 2.12.4 | Apache-2.0 OR MIT | `LICENSE-MIT` |

Dependências de build e teste:

| Pacote | Versão | Licença |
| --- | --- | --- |
| `vite` | 8.3.5 | MIT |
| `@sveltejs/vite-plugin-svelte` | 7.3.1 | MIT |
| `svelte-check` | 4.7.8 | MIT |
| `typescript` | 6.0.3 | Apache-2.0 |
| `vitest` | 5.1.0 | MIT |
| `@tauri-apps/cli` | 2.12.4 | Apache-2.0 OR MIT |
| `@types/node` | 26.6.6 | MIT |
| `lightningcss` | 1.33.0 | MPL-2.0 |

Árvore completa do `node_modules`: 66 pacotes, todos MIT, Apache-2.0, ISC,
BSD-3-Clause ou MPL-2.0. Nenhum GPL ou AGPL.

## Shell Rust

Dependências diretas:

| Crate | Versão | Licença |
| --- | --- | --- |
| `tauri` | 2.12.5 | Apache-2.0 OR MIT |
| `serde` | 1.0.229 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.154 | MIT OR Apache-2.0 |
| `tauri-build` | 2.7.4 | Apache-2.0 OR MIT |

Grafo completo do `cargo metadata`: 397 pacotes, todos com licença declarada,
exceto o próprio `talune-client`, que é privado.

As licenças presentes estão nas famílias MIT, Apache-2.0, BSD-3-Clause, ISC,
Zlib, Unicode-3.0, Unlicense, 0BSD, CC0-1.0 e MPL-2.0, isoladas ou em
combinações com `OR`. Nenhum crate do grafo é GPL ou AGPL.

Alertas registrados, sem bloqueio:

- `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` e `selectors` são
  MPL-2.0, vindos do parsing de HTML do `tauri-utils`. MPL não é GPL; o produto
  não modifica esses arquivos.
- `r-efi` 5.3.0 e 6.0.0 declaram `MIT OR Apache-2.0 OR LGPL-2.1-or-later`.
  A opção exercida é MIT.

## Comandos de auditoria

```powershell
cargo metadata --format-version 1
npm ls --all
```

A leitura de licença por pacote foi feita no `package.json` e no arquivo
`LICENSE` de cada diretório de `node_modules`, e no campo `license` de cada
pacote do `cargo metadata`.
