# Crates vendoradas (patch local)

Este diretório contém cópias locais, via `[patch.crates-io]` no
`Cargo.toml` da raiz, de crates que já compunham a árvore de
dependências — mesmas versões travadas no `Cargo.lock`, sem troca de
upstream:

| Diretório | Crate (versão) | Licença |
|---|---|---|
| `gpui-pre/` | `gpui-pre` 0.3.14 | Apache-2.0 |
| `gpui-fast-wgpu/` | `gpui-fast-wgpu` 0.1.19 | Apache-2.0 |
| `gpui-pre-wgpu/` | `gpui-pre-wgpu` 0.3.14 | Apache-2.0 |

## Por quê

Backdrop blur de verdade nas pílulas flutuantes da topbar (busca,
voltar/avançar, Entrar), como no design de referência. Nem o gpui-pre
nem o gpui-fast-wgpu expõem backdrop-blur por elemento, então o
recurso foi implementado aqui, nos moldes do fork
[sonorahq/gpui](https://github.com/sonorahq/gpui) (Apache-2.0):
primitivo `Backdrop` na cena, API `backdrop_blur`/`backdrop_saturate`/
`backdrop_tint` no `Styled` e passe de blur no renderer wgpu
(pré-render da cena, blur em pirâmide em baixa resolução e compósito
com tint/saturação). O código é implementação própria para o
renderer blade/wgpu desta stack — nenhum código da Sonora foi
copiado; o desenho (API e estratégia de passes) segue o deles, com
este registro de proveniência (ver também `THIRD-PARTY.md`).

## Limites de plataforma

O `Backdrop`/`PrimitiveBatch::Backdrops` só existe no Linux (`#[cfg]`):
os renderers DirectX (Windows) e Metal (macOS) do upstream fazem match
exaustivo e quebrariam. Nessas plataformas `backdrop_blur`/`backdrop_tint`
são no-op (o fundo translúcido some; a janela usa o material nativo —
Mica no Windows 11, blur no macOS — via `background_appearance`).

## Como remover o patch

Apagar a seção `[patch.crates-io]` do `Cargo.toml` raiz e este
diretório `vendor/`; o build volta ao `gpui-pre`/`gpui-fast-wgpu`/
`gpui-pre-wgpu` do crates.io nas mesmas versões.
