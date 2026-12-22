# Nix: flake oficial do Talune (P30b)

Guia para quem **não** é o autor do repo: rodar e construir o Talune com Nix
em NixOS, em outra distro Linux com Nix instalado, e em macOS com nix-darwin.
Não exige checkout de desenvolvimento nem toolchain Rust na máquina — o flake
fixa o nixpkgs (26.05), o rust-overlay e a toolchain de `rust-toolchain.toml`.

## Pré-requisitos

- Nix 2.18+ (single-user ou multi-user; no Linux multi-user é o padrão dos
  instaladores oficiais e o que o builder sandboxado espera).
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

- Rede na primeira vez: o build baixa as dependências do Cargo (o flake usa
  vendor via `Cargo.lock`; a fonte é o checkout/flake local). Builds seguintes
  reusam o store.
- Linux: sessão gráfica Wayland ou X11. O pacote carrega as próprias libs
  (`wayland`, X11/XCB, `fontconfig`, `freetype`, `alsa-lib`, `dbus`,
  `vulkan-loader`, `openh264`) via wrapper de `LD_LIBRARY_PATH` — **não**
  precisa de `nix-ld` nem de libs do sistema para rodar o binário do flake.
  `nix-ld` só importa se você for rodar binários não-Nix fora do flake
  (ex.: ferramentas de debug baixadas soltas) ou mexer no `devShell` com
  binários pré-compilados no PATH:

  ```nix
  # host NixOS / home-manager, opcional
  programs.nix-ld.enable = true;
  ```

## Sistemas cobertos

`flake.nix` usa `flake-utils.lib.eachSystem` com exatamente quatro sistemas —
os que avaliam **e** constroem nativamente, sem binário cruzado:

| Sistema | `packages.<sistema>.talune` | Observação |
|---|---|---|
| `x86_64-linux` | sim | sistema principal (NixOS e distros com Nix) |
| `aarch64-linux` | sim | ex.: placas ARM64, VMs ARM |
| `x86_64-darwin` | sim (avalia) | nixpkgs 26.05 é o último a suportar `x86_64-darwin` (aviso do upstream); build em Intel Mac não testado neste repo |
| `aarch64-darwin` | sim (avalia) | Apple Silicon via nix-darwin |

Fora da lista **não há output**: `i686-linux`, `armv7l-linux`, Windows
(OS nativo não-Nix) etc. Para esses alvos use a matriz de distribuição em
[release-matrix.md](release-matrix.md) (tarball, Homebrew, Flatpak, portable
Windows, `.app`/`.dmg`, musl).

Em cada sistema coberto existem quatro entradas, todas apontando para o mesmo
build: `packages.talune`, `packages.default`, `apps.talune`, `apps.default`.
`nix flake check --all-systems` avalia as quatro e os `devShells`.

## Rodar sem instalar (qualquer sistema coberto)

A partir de um checkout do repo (ou de um flake publicado, trocando `.` pela
referência git):

```console
nix run .            # = nix run .#talune = nix run .#default
nix run .#talune
```

`nix run` constrói (se faltar no store) e executa `bin/talune` do pacote,
com o wrapper de `LD_LIBRARY_PATH` no Linux. Nada fica instalado no perfil;
fechar a janela encerra. Use-o para testar uma versão rapidamente.

## Construir o pacote

```console
nix build .#talune   # = nix build .#default
./result/bin/talune  # atalho para o resultado do build
```

Entrega `./result` (symlink para `/nix/store/...-talune-0.1.0/`): o binário
`bin/talune` já embrulhado com as libs dinâmicas no Linux. `nix build --dry-run`
mostra o plano (derivações que faltam baixar/construir) sem construir nada —
útil para conferir o comando antes de gastar CPU/rede.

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

- **Multi-user** (daemon `nix-daemon`): builds sandboxados funcionam como no
  NixOS; é a configuração recomendada.
- **Single-user**: builds rodam como seu usuário; alguns pacotes que exigem
  sandbox/user namespaces podem falhar — nesse caso, `--no-sandbox` no
  `nix build` é a saída de emergência, não o padrão.
- **Sem flakes por padrão** em instalações antigas: habilite
  `experimental-features = nix-command flakes` (ver Pré-requisitos) ou use
  `--extra-experimental-features 'nix-command flakes'` em cada comando.
- `nix-ld` não é pré-requisito do pacote (ele já traz o wrapper); veja a nota
  em Pré-requisitos.

### macOS com nix-darwin

```console
nix run .#talune     # Apple Silicon e Intel (ver tabela: Intel sem teste de build)
nix build .#talune
./result/bin/talune
```

No darwin não há wrapper de `LD_LIBRARY_PATH`: o GPUI liga nos frameworks do
sistema (Metal/AppKit) e a lista de libs dinâmicas do flake é vazia nesse
sistema. O `.app`/`.dmg` ad-hoc continua sendo o artefato de distribuição
para quem não usa Nix — ver [release-matrix.md](release-matrix.md).

## Desenvolver a partir do flake

```console
nix develop          # devShell: toolchain Rust + pkg-config/clang + libs do build
cargo test --workspace
```

O `devShells.default` expõe as mesmas dependências nativas do pacote (e o
`mold` como linker só no Linux). Fora do `nix develop`, o build quebra por
falta de `pkg-config`/fontconfig no host — sempre rode cargo dentro do shell.

## Verificar o flake

```console
nix flake check                  # sistema local
nix flake check --all-systems    # avalia os 4 sistemas cobertos (sem construir cross)
nix flake show --all-systems     # lista packages/apps/devShells por sistema
nix build .#talune --dry-run     # plano do build local, sem executar
```

`nix flake check --all-systems` **avalia** os drv de todos os sistemas, mas
só **constrói** o do sistema local (`nix build` cruza nada) — um drv darwin
verde aqui significa "avalia e está pronto para construir num Mac", não
"build darwin executado".
