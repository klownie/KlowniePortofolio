{
  description = "Klownie's Carrousel";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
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
          '';

          installPhase = ''
            runHook preInstall
            mkdir -p $out/bin
            mkdir -p $out/share/carrousel
            cp target/release/carrousel $out/bin/
            cp -r target/site $out/share/carrousel/site
            runHook postInstall
          '';

        };

      in
      {
        packages = {
          inherit carrousel;
          default = carrousel;
        };

        devShells.default = pkgs.mkShell {
          packages = buildTools;
        };
      }
    );
}
