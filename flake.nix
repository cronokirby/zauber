{
  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    naersk.url = "github:nix-community/naersk";
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
  };

  outputs = { self, flake-utils, naersk, nixpkgs }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = (import nixpkgs) {
          inherit system;
        };

        naersk' = pkgs.callPackage naersk {};

      in rec {
        packages = {
          default = naersk'.buildPackage {
            src = ./.;
          };
        };

        checks = {
          check  = naersk'.buildPackage { src = ./.; mode = "check"; };
          clippy = naersk'.buildPackage { src = ./.; mode = "clippy"; };
          test   = naersk'.buildPackage {
            src = ./.;
            mode = "test";
            nativeBuildInputs = [pkgs.cargo-nextest];
            cargoTestCommands = _: ["cargo nextest run $cargo_test_options"];
            override = {
              buildPhase = ":";
            };
            doCheck = true;
          };
        };

        devShell = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            cargo
            cargo-nextest
            clippy
            just
            rust-analyzer
            rustc
            rustfmt
          ];
        };
      }
    );
}
