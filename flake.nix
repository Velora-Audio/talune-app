{
  description = "Talune — monorepo (workspace Cargo + cliente Tauri/Svelte)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    crane.url = "github:ipetkov/crane";
    crane.inputs.nixpkgs.follows = "nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { self, nixpkgs, crane, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };
        lib = pkgs.lib;
        isLinux = pkgs.stdenv.isLinux;

        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

        nodejs = pkgs.nodejs_22;
        appVersion = (lib.importJSON ./client/package.json).version;

        # Libs de sistema exigidas pelo Tauri/WebKit no Linux.
        # Mesmo conjunto do shell.nix do moldbench, que compilou
        # `cargo build -p talune-client` com sucesso.
        tauriSystemLibs = with pkgs; [
          webkitgtk_4_1
          gtk3
          libsoup_3
          openssl
          alsa-lib
          dbus
          glib
          cairo
          pango
          gdk-pixbuf
          atk
          librsvg
        ];

        # Fonte Cargo: workspace inteiro, mas só o que o compilador lê.
        # O filtro padrão do crane descarta tauri.conf.json, capabilities
        # e ícones, que o build script do Tauri precisa — por isso o filtro
        # extra para tudo sob src-tauri/. Idem para protocol/fixtures e
        # protocol/schema, embutidos via include_str! nos testes.
        cargoSrc = lib.cleanSourceWith {
          src = ./.;
          filter = path: type:
            let
              strPath = builtins.toString path;
              base = baseNameOf strPath;
            in
            base != "target"
            && base != "result"
            && base != "node_modules"
            && base != "dist"
            && (
              craneLib.filterCargoSources path type
              || (type == "regular" && lib.hasInfix "/src-tauri/" strPath)
              || (type == "regular" && lib.hasInfix "/protocol/fixtures/" strPath)
              || (type == "regular" && lib.hasInfix "/protocol/schema/" strPath)
            );
        };

        cargoCommonLinux = {
          src = cargoSrc;
          strictDeps = true;
          nativeBuildInputs = [ pkgs.pkg-config ];
          buildInputs = tauriSystemLibs;
          # tauri-build embute client/dist no binário e falha sem ele;
          # o frontend nix entra aqui.
          preBuild = ''
            mkdir -p client/dist
            cp -r ${self.packages.${system}.talune-frontend}/share/talune-frontend/dist/. client/dist/
            chmod -R u+w client/dist
          '';
        };

        # Runtime extra, só dlopen (tray-icon): o build do moldbench prova que
        # não é preciso para linkar, mas sem ele o binário aborta na
        # inicialização ("Failed to load ayatana-appindicator3 or
        # appindicator3 dynamic library").
        taluneRuntimeLibs = with pkgs; [
          libayatana-appindicator
        ];

        talune-frontend = pkgs.buildNpmPackage {
          pname = "talune-frontend";
          version = appVersion;
          src = lib.cleanSourceWith {
            src = ./client;
            filter = path: type:
              let base = baseNameOf (builtins.toString path); in
              base != "src-tauri" && base != "node_modules" && base != "dist";
          };
          npmDepsHash = "sha256-K/C+XgocrOx/8Kjec3lmmZypHPBgIooMJjK62Vmd/T0=";
          npmBuildScript = "build";
          nodejs = nodejs;
          # O install padrão (`npm pack --dry-run`) respeita o .gitignore e
          # descartaria dist/ (gitignorado). Só precisamos do dist/.
          installPhase = ''
            runHook preInstall
            mkdir -p $out/share/talune-frontend
            cp -r dist $out/share/talune-frontend/
            runHook postInstall
          '';
          meta = {
            description = "Frontend Svelte do Talune (saída do `vite build`)";
            license = lib.licenses.asl20;
          };
        };

        talune-client-bin = craneLib.buildPackage (cargoCommonLinux // {
          pname = "talune-client";
          version = appVersion;
          cargoExtraArgs = "-p talune-client --features custom-protocol";
          doCheck = false;
        });

        desktopItem = pkgs.makeDesktopItem {
          name = "talune";
          exec = "talune";
          icon = "talune";
          desktopName = "Talune";
          comment = "Talune music client";
          categories = [ "AudioVideo" "Audio" "Music" "Player" ];
          startupWMClass = "Talune";
        };
      in
      {
        packages = {
          talune-frontend = talune-frontend;
        } // lib.optionalAttrs isLinux {
          # Binário cargo como saiu do `cargo build --release`, embrulhado
          # com .desktop e ícones hicolor. Bundle Tauri (.deb) de propósito
          # fora: o `tauri build` reinvoca o cargo com rede e exige
          # dpkg/fakeroot no sandbox (vide docs/nix.md).
          talune-client = talune-client-bin;
          talune = pkgs.stdenv.mkDerivation {
            pname = "talune";
            version = appVersion;
            src = ./client/src-tauri/icons;
            nativeBuildInputs = [ pkgs.makeWrapper pkgs.wrapGAppsHook3 ];
            buildInputs = tauriSystemLibs;
            installPhase = ''
              runHook preInstall
              mkdir -p $out/bin $out/share/applications \
                $out/share/icons/hicolor/32x32/apps \
                $out/share/icons/hicolor/128x128/apps \
                $out/share/icons/hicolor/256x256/apps \
                $out/share/icons/hicolor/512x512/apps
              cp ${talune-client-bin}/bin/talune-client $out/bin/talune
              cp 32x32.png $out/share/icons/hicolor/32x32/apps/talune.png
              cp 128x128.png $out/share/icons/hicolor/128x128/apps/talune.png
              cp 128x128@2x.png $out/share/icons/hicolor/256x256/apps/talune.png
              cp icon.png $out/share/icons/hicolor/512x512/apps/talune.png
              cp ${desktopItem}/share/applications/* $out/share/applications/
              runHook postInstall
            '';
            preFixup = ''
              gappsWrapperArgs+=(--set SSL_CERT_FILE "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt")
              gappsWrapperArgs+=(--prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath taluneRuntimeLibs}")
            '';
            meta = {
              description = "Talune music client (Tauri)";
              license = lib.licenses.asl20;
              mainProgram = "talune";
              platforms = [ "x86_64-linux" ];
            };
          };
          default = self.packages.${system}.talune;
        };

        checks = lib.optionalAttrs isLinux {
          # Gate mínimo da área protocol, igual ao CI (`cargo test -p talune-protocol`).
          protocol =
            let
              protocolDeps = craneLib.buildDepsOnly {
                src = cargoSrc;
                strictDeps = true;
                pname = "talune-protocol";
                cargoExtraArgs = "-p talune-protocol";
              };
            in
            craneLib.cargoTest {
              src = cargoSrc;
              strictDeps = true;
              cargoArtifacts = protocolDeps;
              cargoExtraArgs = "-p talune-protocol";
            };
        };

        devShells.default = pkgs.mkShell ({
          nativeBuildInputs = [ rustToolchain nodejs pkgs.pkg-config ];
          shellHook = ''
            echo "Talune nix shell — $(rustc --version), node $(node --version)"
            echo "frontend: npm --prefix client ci && npm --prefix client run build"
            echo "rust:     cargo build -p talune-client   # dist/ precisa existir; rode o build do frontend antes"
          '' + lib.optionalString isLinux ''
            export LD_LIBRARY_PATH="${lib.makeLibraryPath (tauriSystemLibs ++ taluneRuntimeLibs)}:$LD_LIBRARY_PATH"
            # `nix develop` exporta $out=./outputs/out e injeta `-rpath $out/lib`
            # no NIX_LDFLAGS; com espaço no caminho do repo ("Velora Audio") isso
            # quebra o linker (word splitting). Remove só essa entrada.
            NIX_LDFLAGS="''${NIX_LDFLAGS//-rpath ''${out}\/lib/}"
          '';
        } // lib.optionalAttrs isLinux {
          inputsFrom = [ talune-client-bin ];
        });
      });
}
