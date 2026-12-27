# Nix: flake oficial do Talune (P30b)

Guia para quem **não** é o autor do repo: rodar e instalar o Talune com Nix
em NixOS e em outra distro Linux com Nix instalado. Não exige checkout de
desenvolvimento nem toolchain Rust na máquina — o pacote baixa o binário
pré-compilado da GitHub Release (o flake fixa o nixpkgs 26.11; a toolchain
Rust só aparece no `devShell` de desenvolvimento).

## Pré-requisitos

- Nix 2.18+ (single-user ou multi-user; no Linux multi-user é o padrão dos
  instaladores oficiais).
- Flakes e o novo CLI habilitados. Se os comandos abaixo falharem com
  `error: experimental Nix feature 'flakes' is disabled`, habilite de forma
  permanente em `~/.config/nix/nix.conf` (single-user) ou
  `/etc/nix/nix.conf` (multi-user), ou passe a flag por comando:

  ```ini
  experimental-features = nix-command flakes
  ```

  ```console
  nix --extra-experimental-features 'nix-command flakes' run .
  ```

- Rede na primeira vez: o pacote baixa o tarball da release. Usos seguintes
  reusam o store.
- Linux x86_64: o pacote carrega as próprias libs (`wayland`, X11/XCB,
  `fontconfig`, `freetype`, `alsa-lib`, `dbus`, `vulkan-loader`, `openh264`)
  via wrapper de `LD_LIBRARY_PATH` — **não** precisa de `nix-ld` nem de libs
  do sistema para rodar o binário do flake. `nix-ld` só importa se você for
  rodar binários não-Nix fora do flake (ex.: ferramentas de debug baixadas
  soltas) ou mexer no `devShell` com binários pré-compilados no PATH:

  ```nix
  # host NixOS / home-manager, opcional
  programs.nix-ld.enable = true;
  ```

## Sistemas cobertos

`flake.nix` usa `flake-utils.lib.eachSystem` com três sistemas. O `devShell`
existe nos três; o **pacote binário** existe só onde há tarball de release
(hoje: `x86_64-linux`):

| Sistema | `packages.<sistema>.talune` | Observação |
|---|---|---|
| `x86_64-linux` | sim | sistema principal (NixOS e distros com Nix) |
| `aarch64-linux` | não (só devShell) | sem tarball publicado; ver matriz de distribuição |
| `aarch64-darwin` | não (só devShell) | sem tarball publicado; ver matriz de distribuição |

Sem `x86_64-darwin`: o nixpkgs 26.11 removeu o suporte (26.05 foi o último).

Fora do `x86_64-linux` use a matriz de distribuição em
[release-matrix.md](release-matrix.md) (tarball, Homebrew, Flatpak, portable
Windows, `.app`/`.dmg`, musl) ou compile via `nix develop` + cargo.

No `x86_64-linux` existem quatro entradas, todas apontando para o mesmo
pacote: `packages.talune`, `packages.default`, `apps.talune`, `apps.default`.

## Rodar sem instalar (x86_64-linux)

A partir de um checkout do repo (ou de um flake publicado, trocando `.` pela
referência git):

```console
nix run .            # = nix run .#talune = nix run .#default
nix run .#talune
```

`nix run` baixa o tarball da release (se faltar no store) e executa
`bin/talune` do pacote, com o wrapper de `LD_LIBRARY_PATH`. Nada fica
instalado no perfil; fechar a janela encerra. Use-o para testar uma versão
rapidamente. Nada é compilado: o binário vem pronto da pipeline de release
(tag `v*`).

## Baixar o pacote

```console
nix build .#talune   # = nix build .#default (só baixa + desembrulha, sem compilar)
./result/bin/talune  # atalho para o resultado
```

Entrega `./result` (symlink para `/nix/store/...-talune-0.2.1/`): o binário
`bin/talune` já com o interpretador ajustado para o store (patchelf) e
embrulhado com as libs dinâmicas. `nix build --dry-run` mostra o plano
(derivações que faltam baixar) sem baixar nada — útil para conferir o comando
antes de gastar rede.

Para instalar no perfil do usuário (persiste entre sessões, removível):

```console
nix profile install .#talune
nix profile list                 # ver o item instalado
nix profile remove talune        # ou o índice mostrado pelo list
```

## Por ambiente

### NixOS

Nenhuma opção de módulo é necessária: o flake é autocontido. O caminho
suportado é o do usuário (`nix run`/`nix build` acima). Quem quiser o binário
sempre disponível pode instalar no perfil. O repo não publica um módulo
NixOS: declarativamente, o pacote entra como valor do sistema a partir do
input do flake, por exemplo:

```nix
# na configuração que consome o Talune como input `talune`
environment.systemPackages = [
  inputs.talune.packages.${pkgs.stdenv.hostPlatform.system}.talune
];
```

### Outra distro Linux com Nix (single- ou multi-user)

Os mesmos comandos: `nix run .`, `nix build .#talune`, `nix profile install`.
Diferenças práticas:

- **Multi-user** (daemon `nix-daemon`): funciona como no NixOS; é a
  configuração recomendada.
- **Single-user**: downloads rodam como seu usuário.
- **Sem flakes por padrão** em instalações antigas: habilite
  `experimental-features = nix-command flakes` (ver Pré-requisitos) ou use
  `--extra-experimental-features 'nix-command flakes'` em cada comando.
- `nix-ld` não é pré-requisito do pacote (ele já traz o wrapper); veja a nota
  em Pré-requisitos.

### macOS com nix-darwin

Sem pacote binário (não há tarball darwin publicado). Opções: o `.app`/`.dmg`
ad-hoc da [matriz de distribuição](release-matrix.md), ou compilar via
`nix develop` + `cargo build --release` no checkout.

## Desenvolver a partir do flake

```console
nix develop          # devShell: toolchain Rust + pkg-config/clang + libs do build
cargo test --workspace
```

O `devShells.default` expõe as dependências nativas para compilar o app (e o
`mold` como linker só no Linux). Fora do `nix develop`, o build quebra por
falta de `pkg-config`/fontconfig no host — sempre rode cargo dentro do shell.

## Verificar o flake

```console
nix flake metadata               # resolve os inputs (sem baixar o tarball)
nix flake check                  # sistema local (baixa o tarball + patchelf, sem compilar Rust)
nix flake show --all-systems     # lista packages/apps/devShells por sistema
nix build .#talune --dry-run     # plano do fetch local, sem executar
```

`nix flake check --all-systems` avalia os `devShells` dos três sistemas; o
pacote só existe (e só é checado) no `x86_64-linux`.
