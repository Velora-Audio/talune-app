{
  description = "Talune-GPUI: cliente TIDAL nativo em Rust + GPUI-KIT";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils/v1.0.0";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    # Sistemas avaliados (devShell em todos). O pacote binário existe só
    # onde há tarball de release (hoje: x86_64-linux) — ver docs/nix.md.
    # Sem x86_64-darwin: o nixpkgs 26.11 removeu o suporte (26.05 foi o último).
    flake-utils.lib.eachSystem
      [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ]
      (
        system:
        let
          overlays = [ (import rust-overlay) ];
          pkgs = import nixpkgs {
            inherit system overlays;
          };
          rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          build-dependencies = with pkgs; [
            pkg-config
            clang
            nasm # rav1d (AV1 do alhazen-core) monta assembly
            rustToolchain
          ];
          # Libs dinâmicas (Linux) para o wrapper do binário pré-compilado
          # e para o devShell. No darwin a lista é vazia.
          dynamic-libraries =
            with pkgs;
            lib.optionals stdenv.hostPlatform.isLinux [
              wayland

              vulkan-loader
              vulkan-headers

              libxcb
              libxkbcommon

              libx11
              libxcursor
              libxi
              libxrandr

              fontconfig
              freetype
              alsa-lib

              dbus # backend Secret Service do keyring no Linux

              sqlite # rusqlite linka -lsqlite3 no sistema

              openh264 # H.264 das capas animadas e vídeos (aberta por dlopen via libloading)
              libva # H.264 por hardware (VA-API, aberta por dlopen em h264_vaapi)
            ];
          version = "0.2.1";
          talune = pkgs.stdenv.mkDerivation {
            pname = "talune";
            inherit version;
            # Binário pré-compilado pela pipeline de release (tag v*):
            # o flake NÃO compila Rust, só desembrulha o tarball.
            src = pkgs.fetchurl {
              url = "https://github.com/Velora-Audio/talune-app/releases/download/v${version}/talune-${version}-x86_64-linux.tar.gz";
              hash = "sha256-jtok6bWztHo/w7wgGuE4psBVHOaHQ2AkU1zC4vTm0sQ=";
            };
            nativeBuildInputs = with pkgs; [
              autoPatchelfHook
              makeWrapper
            ];
            buildInputs = dynamic-libraries;
            dontConfigure = true;
            dontBuild = true;
            # O tarball tem um único diretório `talune/` (bin + .desktop +
            # ícone + docs); o unpack padrão já deixa o cwd nele.
            installPhase = ''
              runHook preInstall
              mkdir -p $out/bin $out/share/applications $out/share/icons/hicolor/scalable/apps $out/share/doc/talune
              install -Dm755 talune $out/bin/talune
              install -Dm644 com.talune.client.desktop $out/share/applications/com.talune.client.desktop
              install -Dm644 com.talune.client.svg $out/share/icons/hicolor/scalable/apps/com.talune.client.svg
              install -Dm644 CHANGELOG.md THIRD-PARTY.md -t $out/share/doc/talune/
              runHook postInstall
            '';
            # autoPatchelfHook acerta o interpretador ELF + RPATH para o
            # store; o wrapper cobre o que é aberto por dlopen (openh264).
            postFixup = ''
              wrapProgram $out/bin/talune \
                --suffix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath dynamic-libraries}
            '';
            meta = {
              description = "Talune-GPUI: cliente TIDAL nativo em Rust + GPUI-KIT";
              mainProgram = "talune";
            };
          };
        in
        {
          devShells.default =
            with pkgs;
            mkShell {
              buildInputs = build-dependencies ++ dynamic-libraries;
              packages = lib.optionals stdenv.hostPlatform.isLinux [ mold ];
              env = {
                RUST_BACKTRACE = "1";
                LD_LIBRARY_PATH = lib.makeLibraryPath dynamic-libraries;
              }
              // lib.optionalAttrs stdenv.hostPlatform.isLinux {
                CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
                CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
              };
            };
        }
        // pkgs.lib.optionalAttrs (system == "x86_64-linux") {
          packages = {
            inherit talune;
            default = talune;
          };
          apps = {
            talune = {
              type = "app";
              program = "${talune}/bin/talune";
              meta.description = "Talune-GPUI: cliente TIDAL nativo em Rust + GPUI-KIT";
            };
            default = self.apps.${system}.talune;
          };
        }
      );
}
