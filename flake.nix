{
  description = "Talune-GPUI: cliente TIDAL nativo em Rust + GPUI-KIT";

  inputs = {
    nixpkgs.url      = "github:NixOS/nixpkgs/nixos-26.05";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url  = "github:numtide/flake-utils/v1.0.0";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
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
        dynamic-libraries = with pkgs; [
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

          openh264 # H.264 das capas animadas e vídeos (aberta por dlopen via libloading)
        ];
      in
      {
        packages.default = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
          pname = "talune";
          version = "0.1.0";
          src = ./.;
          cargoLock = {
            lockFile = ./Cargo.lock;
            outputHashes = {
              "talune-protocol-1.1.0" = "sha256-k0E7XbRT9ipEi7wlUhln4WyxESSDb6OR7MhyYxdbKVc=";
            };
          };
          nativeBuildInputs = build-dependencies;
          buildInputs = dynamic-libraries;
          postFixup = ''
            wrapProgram $out/bin/talune \
              --suffix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath dynamic-libraries}
          '';
        });
        apps.default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/talune";
        };
        devShells.default = with pkgs; mkShell {
          buildInputs = build-dependencies ++ dynamic-libraries;
          packages = lib.optionals stdenv.isLinux [ mold ];
          env = {
            RUST_BACKTRACE = "1";
            LD_LIBRARY_PATH = lib.makeLibraryPath dynamic-libraries;
          } // lib.optionalAttrs stdenv.isLinux {
            CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
            CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
          };
        };
      }
    );
}
