# Spec — Configurações com Janela, scrobble ao vivo e idioma instantâneo

Data: 2026-11-14 · Branch: `feat/settings-scrobble-colecao` (worktree `settings-scrobble-colecao`) · Wire: sem mudança

## 1. Objetivo

Três fatias nas Configurações do cliente, sem simular campo do wire (ADR 0005
R1/R8):

1. **Seção Janela** com a preferência local opt-in "Fechar continua tocando".
2. **Scrobble ao vivo** na seção Integrações: "Ouvindo agora" com a faixa atual
   do Tocador e contagem de pendentes refrescada a cada troca de faixa.
3. **Idioma instantâneo**: garantir que escolher um idioma aplica na hora,
   persiste e sobrevive ao reinício; corrigir a fuga de "sistema".

Inspirado no comportamento do tidalfast (`labs/refs/CIoudGuy__tidalfast`,
somente leitura): preferência `keep_playing_when_closed` opt-in desligada por
padrão, com a música seguindo quando a janela fecha. Nenhum código de `labs`
entrou no produto.

A spec pedida em `tasks/spec-settings-ia.md` **não existe** no worktree, no
repo principal nem em `docs/specs`; este documento é a spec da fatia. A nota
fica registrada como gap de processo (§7).

## 2. Seções de Configurações

Ordem fixa com ids estáveis: `conta`, `audio`, `aparencia`, `idioma`,
`janela` (novo), `integracoes`, `sobre`. Todos os ids de linha anteriores
continuam válidos (`audio.qualidade`, `audio.saida`, `audio.exclusivo`,
`aparencia.*`, `capas.animadas`, `idioma.preferencia`, `scrobble.lastfm`,
`sobre.versao`); o item novo é `janela.fechar`. Deep link `#/settings/janela`
e `#/settings/janela.fechar` resolvem para a seção nova.

## 3. Fechar continua tocando (opt-in)

- `src/lib/configuracoes/fecharContinuaTocando.svelte.ts`: preferência local
  (`localStorage`, chave `talune.fechar-continua-tocando`, **padrão
  desligado**). `definir(valor)` grava a escolha e manda o estado ao shell;
  recusa do shell reverte escolha e gravação, marcando `erro`.
  `sincronizar()` repõe o estado no shell quando as Configurações abrem (o
  Rust nasce desligado a cada processo).
- Comando novo do shell: `janela_fechar_oculta_set` (`src-tauri`), DTO
  `JanelaFecharOculta { oculta: bool }`. Estado `FecharOcultaJanela
  (Mutex<bool>)` gerenciado, sempre `false` ao subir o processo. Sem leitura
  de `localStorage` no Rust: o WebView é a única fonte da escolha e o shell
  recebe o valor por comando.
- `on_window_event` (`src-tauri/src/lib.rs`): no Windows e no Linux,
  `CloseRequested` na janela `main` com a preferência ligada faz
  `prevent_close()` + `hide()`; o processo e o áudio seguem vivos. Reabrir
  (novo processo do app) mostra a janela de novo via
  `tauri_plugin_single_instance` (`reexibir_janela`). No macOS nada muda:
  fechar já esconde sem sair.
- Fora do escopo desta fatia (Fase 5 do GOALS.md): menu de tray, item "Sair"
  no menu, autostart. Sem tray, fechar com a opção ligada esconde a janela e a
  volta é reabrir o app; registrado como próximo passo.

## 4. Scrobble ao vivo ("Ouvindo agora")

- `src/lib/ipc/scrobble.svelte.ts` ganha `atualizarStatus()`: revalida
  `scrobble_status` e reaplica `conectado/usuario/pendentes` sem tocar no
  opt-in. Recusa de contrato (`unsupported_method`/`unsupported_capability`)
  marca `disponivel = false`; falha comum fica silenciosa (a contagem fica
  defasada, sem ruído na UI).
- `Settings.svelte` tem um `$effect` que observa `tocador.faixaId` (a troca de
  faixa que o Tocador aplica nos eventos de status, equivalente do
  `track.started`) e, com sessão conectada, chama `atualizarStatus()`; a
  contagem de pendentes e o texto "conectado como" ficam vivos.
- A linha "Ouvindo agora" aparece na seção Integrações quando há sessão
  conectada e faixa atual: título e artista do `tocador.foto` (sem rótulo
  inventado; título ausente cai em "Carregando…" até o `queue_track`
  responder) e marca "Pausado" quando `tocador.tocando` é falso. É
  `role="status"` para leitor de tela.

### Gap de contrato (registrado, não resolvido aqui)

O core já chama `track.updateNowPlaying` do Last.fm (talune-api
`lastfm.rs::now_playing`, com o `now_playing` marcado no fluxo de scrobble de
`talune-engine-dispatch`), mas não há método no wire para o cliente empurrar
"tocando agora" na hora do início da faixa (`track.started`). Nenhum comando
novo foi inventado no shell: o "Ouvindo agora" desta fatia é espelho local do
estado do Tocador, e o envio real ao Last.fm continua sendo decidido pelo
core no fluxo de scrobble. Quando o protocolo/core expuser o método de
now-playing com a semântica de início de faixa, o cliente remove o gap: a
troca para "enviar de verdade" é adicionar o comando no shell e chamar no
mesmo `$effect`, sem mudança na UI.

## 5. Idioma instantâneo

- `OPCOES_IDIOMA` (`sistema` + `pt-BR`/`en`/`es`) e o segmentado na seção
  Idioma já existiam; o fluxo `escolherIdioma` → `definirPreferenciaIdioma`
  → `idiomaAtual.definir` aplicava na hora. O bug era de persistência do
  valor "sistema":
  - **Causa**: `definirPreferenciaIdioma` gravava `sistema` e depois
    `idiomaAtual.definir(resolverIdiomaInicial())` — e `EstadoIdioma.definir`
    grava de novo o idioma **resolvido**, sobrescrevendo `sistema`. Na
    próxima sessão o app voltava fixo no idioma anterior, nunca em "sistema".
    Além disso, `resolverIdiomaInicial` lia a preferência ainda gravada
    (`en`, por exemplo) e "voltar ao sistema" resolvia para `en`, não para o
    idioma do navegador.
  - **Correção**: `resolverIdiomaSistema()` (novo em
    `src/lib/i18n/idioma.svelte.ts`) resolve a etiqueta do navegador sem ler
    o que está gravado; `preferenciaEfetiva('sistema')` usa essa função; e
    `definirPreferenciaIdioma` aplica primeiro e persiste por último, então
    o valor bruto (`sistema`/`pt-BR`/`en`/`es`) sobrevive no
    `localStorage`. `EstadoIdioma.definir` continua persistindo (é a API da
    camada i18n), e a preferência sempre é regravada depois.
- Testes: `src/lib/configuracoes/idioma.test.ts` (novo) cobre catálogo,
  leitura/validação, aplicação na hora, persistência e voltar ao sistema;
  `src/lib/i18n/idioma.test.ts` cobre `resolverIdiomaSistema`.

## 6. Como testar

- **Idioma**: abrir `#/settings/idioma`, escolher Español — a interface troca
  na hora. Fechar e abrir o app: continua Español. Escolher Sistema com o
  Windows em inglês: vira English na hora e, reabrindo, continua System
  (antes regravava o idioma resolvido e o "System" se perdia).
- **Fechar continua tocando**: em `#/settings/janela`, ligar "Fechar continua
  tocando" (matar o app e reabrir mantém ligado). Tocar uma faixa, fechar a
  janela no Windows: a janela some, o áudio segue; abrir o app de novo traz a
  janela com a fila intacta. Desligar a opção e fechar: o app sai e o áudio
  para. No macOS a janela sempre esconde, independente do interruptor.
- **Scrobble ao vivo**: com sessão Last.fm conectada e scrobble ligado, tocar
  uma faixa: a linha "Ouvindo agora" aparece com título e artista; avançar a
  faixa: a linha troca e a contagem "N faixas na fila" sobe sem recarregar a
  página. Pausar: aparece "Pausado". Sem sessão, a linha não aparece.

## 7. Gaps e pendências

1. `tasks/spec-settings-ia.md` não existe (nem em worktree, nem no repo
   principal); esta spec cobre a fatia e o gap fica anotado para o dono.
2. Now-playing no wire (§4): cliente espelha localmente; envio ao Last.fm no
   `track.started` depende de método novo no protocolo/core.
3. Tray e "Sair" explícito (Fase 5 do GOALS.md): sem tray, reabrir é por novo
   processo (single instance). Documentado, não implementado.
4. `atualizarStatus` silencia falhas comuns de propósito; quando houver
   telemetria de IPC, vale rastrear (sem rastro novo nesta fatia).
5. Sincronização do flag do shell só acontece quando as Configurações abrem;
   se a preferência for gravada e o app reiniciar sem abrir as Configurações,
   o fechar volta a sair até a próxima abertura das Configurações (o
   `localStorage` continua verdadeiro e a UI mostra ligado). Gap aceitável
   enquanto a preferência vive só no WebView; um `get`/set persistente no
   shell eliminaria.

## 8. Gate

`npm run check` (0 erros, 0 avisos), `npm run test` (141 arquivos, 1672
testes), `npm run lint:css` (72 .svelte), `cargo fmt --all --check`, clippy
`-D warnings` e `cargo test` (167) verdes no `src-tauri` (com
`CARGO_TARGET_DIR` fora do caminho com espaço e o sidecar copiado do checkout
principal). Não rodou: app Tauri em execução (validar §6 com o app aberto).
