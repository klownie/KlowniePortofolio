{
  description = "Klownie's Carrousel";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    wrappers.url = "github:lassulus/wrappers";
  };

  outputs = { self, nixpkgs, flake-utils, wrappers }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };

        wasm-bindgen-cli = pkgs.rustPlatform.buildRustPackage {
          pname = "wasm-bindgen-cli";
          version = "0.2.130";

          src = pkgs.fetchCrate {
            pname = "wasm-bindgen-cli";
            version = "0.2.130";
            hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
          };

          cargoHash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
        };

        buildTools = with pkgs; [
          cargo
          rustc
          cargo-leptos
          lld
          wasm-pack
          dart-sass
          binaryen
          nodejs
          wasm-bindgen-cli
        ];

        carrousel = pkgs.rustPlatform.buildRustPackage {
          pname = "carrousel";
          version = "0.1.0";
          meta.mainProgram = "carrousel";

          src = ./.;
          cargoLock = {
            lockFile = ./Cargo.lock;
            outputHashes = {
              "leptos-md-0.2.0" = "sha256-2tyA0CZXEKiROxo0Yeca/nClQHRYUPh73GeBLf4Uh9I=";
            };
          };

          nativeBuildInputs = buildTools;
          buildPhase = ''
            cargo leptos build --release
            CARGO_TARGET_DIR=target-resize \
            cargo build --release --features resize --bin carrousel
          '';

          installPhase = ''
            runHook preInstall
            mkdir -p $out/bin
            mkdir -p $out/share/carrousel
            cp target/release/carrousel $out/bin/
            cp -r target/site $out/share/carrousel/site
            cp target-resize/release/carrousel $out/bin/carrousel-resize
            runHook postInstall
          '';

        };

        carrouselWrapper = wrappers.lib.wrapModule
          ({ config, lib, ... }: {
            options = {
              rootDir = lib.mkOption {
                type = lib.types.str;
                default = "${carrousel}/share/carrousel/site";
                description = "Leptos site directory";
              };

              addr = lib.mkOption {
                type = lib.types.str;
                default = "127.0.0.1:3000";
                description = "Address the server listens on";
              };

              pkgDir = lib.mkOption {
                type = lib.types.str;
                default = "pkg";
                description = "Address the server listens on";
              };

              canvasDir = lib.mkOption {
                type = lib.types.str;
                default = "${carrousel}/share/carrousel/site/canvas/Canvas";
                description = "Directory Containing all the .canvas";
              };

              assetsDir = lib.mkOption {
                type = lib.types.str;
                default = "${carrousel}/share/carrousel/site/canvas/Canvas/assets";
                description = "Directory Containing all the .canvas";
              };

              smallAssetsDir = lib.mkOption {
                type = lib.types.str;
                default = "${carrousel}/share/carrousel/site/canvas/Canvas/small_assets";
                description = "Directory Containing all the .canvas";
              };

              extraEnv = lib.mkOption {
                type = lib.types.attrsOf lib.types.str;
                default = {};
                description = "Additional environment variables";
              };
            };

            config = {
              package = carrousel;
              env = config.extraEnv // {
                LEPTOS_SITE_ROOT = config.rootDir;
                LEPTOS_SITE_ADDR = config.addr;
                LEPTOS_SITE_PKG_DIR = config.pkgDir;
                CARROUSEL_CANVAS_DIR = config.canvasDir;
                CARROUSEL_ASSETS_DIR = config.assetsDir;
                CARROUSEL_SMALL_ASSETS_DIR = config.smallAssetsDir;
              };
            };
          });


        wrappedCarrousel = carrouselWrapper.apply { inherit pkgs; };

      in
      {

        packages = {
          default = wrappedCarrousel.wrapper;
          carrousel = wrappedCarrousel.wrapper;
        };

        devShells.default = pkgs.mkShell {
          packages = buildTools;
        };

      }
    );
}
