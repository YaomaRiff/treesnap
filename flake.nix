{
  description = "TreeSnap - A project snapshot tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        # Rust 项目构建
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "treesnap";
          version = "0.1.0";
          src = ./.;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          meta = with pkgs.lib; {
            description = "A project snapshot tool";
            homepage = "https://github.com/YaomaRiff/treesnap";
            license = licenses.mit;
            maintainers = [ ];
          };
        };

        # 可选：开发环境
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            rustc
            cargo
            rust-analyzer
            clippy
            rustfmt
          ];
        };
      }
    );
}
