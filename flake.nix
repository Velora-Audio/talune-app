{
  description = "Talune-GPUI: cliente TIDAL nativo em Rust + GPUI-KIT";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils/v1.0.0";
    talune-core = {
      url = "github:Velora-Audio/talune-core/d68c8cbf01d05ea1085ae4f86baf1cbefccfbc5c";
      flake = false;
    };
    talune-protocol = {
      url = "github:Velora-Audio/talune-protocol/d3fd170f30588714f05cd5d6017a9db7c5352bce";
      flake = false;
    };
    talune-audio = {
      url = "github:Velora-Audio/talune-audio/04fa5e4702a03d41192e87ea662f71177eeba4d7";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      talune-core,
      talune-protocol,
      talune-audio,
      ...
    }:
    # Sistemas cobertos pelo flake oficial (P30b): só os que avaliam e
    # constroem nativamente, sem binário cruzado. Fora desta lista
    # (i686-linux, armv7l-linux, …) não há output — ver docs/nix.md.
    flake-utils.lib.eachSystem
      [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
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
            pkg-config # For dynamically linked libraries
            clang
            makeWrapper # To provide LD_LIBRARY_PATH to the final binary
            rustToolchain
          ];
          # Libs dinâmicas só existem no Linux; no darwin o GPUI liga nos
          # frameworks do sistema e a lista vazia deixa o drv avaliar.
          dynamic-libraries =
            with pkgs;
            lib.optionals stdenv.isLinux [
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

              dbus # libdbus: backend Secret Service do keyring no Linux

              sqlite # rusqlite 0.43 unificado linka -lsqlite3 no sistema

              openh264 # H.264 das capas animadas e vídeos (aberta por dlopen via libloading)
            ];
          desktopItem = pkgs.makeDesktopItem {
            name = "talune";
            exec = "talune";
            icon = "talune";
            desktopName = "Talune";
            comment = "Talune music client";
            categories = [ "AudioVideo" "Audio" "Music" "Player" ];
          };
          talune = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
            pname = "talune";
            version = "0.1.0";
            src = ./.;
            postInstall = ''
              mkdir -p $out/share/applications $out/share/icons/hicolor/scalable/apps
              cp ${desktopItem}/share/applications/* $out/share/applications/
              cp $sourceRoot/legacy/client/public/favicon.svg $out/share/icons/hicolor/scalable/apps/talune.svg
            '';
            cargoLock = {
              lockFile = ./Cargo.lock;
              outputHashes = {
                "talune-protocol-1.1.0" = "sha256-k0E7XbRT9ipEi7wlUhln4WyxESSDb6OR7MhyYxdbKVc=";
              };
            };
            nativeBuildInputs = build-dependencies;
            buildInputs = dynamic-libraries;
            # A suite roda no build (doCheck padrão) e um teste exige fuso
            # horário real (America/Sao_Paulo); o sandbox não tem zoneinfo.
            env.TZDIR = "${pkgs.tzdata}/share/zoneinfo";
            # O Cargo.toml do workspace referencia os repos irmãos por
            # caminho de host ("../Velora Audio/source/..."), que não
            # existe no sandbox puro do build. Recria esse layout via
            # symlink para as fontes pinadas dos inputs (flake = false).
            postUnpack = ''
              mkdir -p "$sourceRoot/../Velora Audio/source"
              ln -s ${talune-core} "$sourceRoot/../Velora Audio/source/talune-core"
              ln -s ${talune-protocol} "$sourceRoot/../Velora Audio/source/talune-protocol"
              ln -s ${talune-audio} "$sourceRoot/../Velora Audio/source/talune-audio"
            '';
            # O wrapper de LD_LIBRARY_PATH só faz sentido no Linux (dinâmico).
            postFixup = pkgs.lib.optionalString pkgs.stdenv.isLinux ''
              wrapProgram $out/bin/talune \
                --suffix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath dynamic-libraries}
            '';
            meta = {
              description = "Talune-GPUI: cliente TIDAL nativo em Rust + GPUI-KIT";
              mainProgram = "talune";
            };
          });
        in
        {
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
          devShells.default =
            with pkgs;
            mkShell {
              buildInputs = build-dependencies ++ dynamic-libraries;
              packages = lib.optionals stdenv.isLinux [ mold ];
              env = {
                RUST_BACKTRACE = "1";
                LD_LIBRARY_PATH = lib.makeLibraryPath dynamic-libraries;
              }
              // lib.optionalAttrs stdenv.isLinux {
                CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
                CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
              };
            };
        }
      );
}
