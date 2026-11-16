# Spec — Busca e layout das Configurações

Data: 2026-11-15 · Branch: `feat/v2-settings` · Wire: sem mudança

## 1. Objetivo

Corrigir a busca das Configurações e ajustar a tela sem tocar em contrato, ids
de seção ou ids de linha (`docs/specs/2026-11-14-settings-janela-scrobble-ao-vivo.md`
§2 continua valendo: `conta`, `audio`, `aparencia`, `idioma`, `janela`,
`integracoes`, `sobre`; `audio.*`, `aparencia.*`, `capas.animadas`,
`idioma.preferencia`, `janela.fechar`, `scrobble.lastfm`, `sobre.versao`,
`sobre.atualizacao`).

## 2. Bugs corrigidos

1. **Índice só em pt-BR.** `CATALOGO_CONFIGURACAO` (em `Settings.svelte`)
   guarda chave de título, chaves de descrição, seção e palavras por idioma;
   `itensConfiguracao(dicio, idioma)` resolve tudo com `t()` no idioma ativo.
   O índice passa a casar o texto que a tela mostra: `window`, `update` e
   `account` acham suas linhas em inglês; `ventana`, `actualización` e `cuenta`
   em espanhol.
2. **Separadores.** `normalizarConfiguracao` dobra `-`, `_`, `.` e `/` em
   espaço e colapsa espaços nos dois lados, mantendo a remoção de acento:
   `bit perfect` casa `bit-perfect`, `last fm` casa `last.fm`.
3. **Termo perdido na navegação.** O termo vive em
   `src/lib/configuracoes/buscaTermo.svelte.ts` (`$state` de módulo), então
   trocar de seção ou entrar por deep link não apaga a busca.
4. **Scroll contra a busca.** O efeito de scroll do deep link não rola
   enquanto a busca filtra (`if (buscaAtiva) return;`).
5. **Índice sumindo na busca.** O índice lista todas as seções, com contagem
   de resultados por seção quando a busca está ativa. Seção com zero resultados
   fica `aria-disabled="true"`, fora da ordem de tab e sem navegação. Um
   `role="status"` com `aria-live="polite"` anuncia "N resultados".
6. **Esc com campo vazio.** `SettingsSearch` tira o foco do campo em vez de não
   fazer nada; com texto, continua limpando.
7. **`sobre.versao` fora do filtro.** A linha agora é envolvida por
   `{#if visivel('sobre.versao')}`, como as demais.
8. **Integrações sumindo.** A seção e a linha `scrobble.lastfm` continuam
   montadas quando `scrobble.disponivel` é falso; a linha fica desabilitada com
   a nota `ajustes.indisponivel` ("Indisponível no contrato atual.") e
   segue achável na busca.
9. **Vazio sem o termo.** `SettingsEmpty` ganha `termo` e repete o que foi
   digitado em `ajustes.vazio.corpo.termo`.

## 3. Layout

- Título "Configurações" visível no topo (`h1` com `data-focus-key`), com a
  busca à direita na mesma linha; o contador de resultados fica sob a busca.
- Seções continuam em cards: título e descrição fora, linhas dentro
  (`SettingsSection`), espaçamento, raio e tipografia só por token.
- Sem componente novo: `SettingsSearch`, `SettingsSection`, `SettingRow` e
  `SettingsEmpty` foram ajustados no lugar.

## 4. Testes

- `src/lib/configuracoes/busca.test.ts`: dobra de separadores nos dois lados,
  contagem por seção.
- `src/lib/configuracoes/buscaTermo.test.ts`: termo sobrevive à tela.
- `src/components/configuracoes/SettingsSearch.test.ts`: Esc vazio tira o foco.
- `src/components/configuracoes/SettingsEmpty.test.ts`: termo na mensagem.
- `src/routes/settings.test.ts`: índice em en/es, ausência de texto de outro
  idioma em pt-BR, separadores no catálogo real, termo persistido entre seções,
  guarda do scroll, contagem e `aria-disabled` no índice, `aria-live`, filtro de
  `sobre.versao`, Integrações com Last.fm indisponível, vazio com o termo.

## 5. Gaps

1. O termo da busca vive só na memória da sessão do WebView; reabrir o app
   começa com o campo vazio. Persistir em `localStorage` exigiria decidir
   quando limpar — fora desta fatia.
2. `janela.fechar` segue como no outro agente; esta fatia não toca no texto nem
   na lógica da linha.
3. A mensagem de indisponibilidade usa uma chave que já existia
   (`ajustes.scrobble.indisponivel`); o texto passou a ser "Indisponível nesta
   versão." nos três idiomas.
