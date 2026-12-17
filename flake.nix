{
  description = "Klownie Portfolio";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };

        wasm-bindgen-cli = pkgs.rustPlatform.buildRustPackage rec {
          pname = "wasm-bindgen-cli";
          version = "0.2.130";

          src = pkgs.fetchCrate {
            inherit pname version;
            hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
          };

          cargoHash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";

          meta = {
            description = "CLI tool for wasm-bindgen";
            homepage = "https://github.com/wasm-bindgen/wasm-bindgen";
          };
        };
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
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
        };
      }
    );
}
