{
  description = "Magnus Effect Projectile Dynamics - Python & LaTeX environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ (import rust-overlay) ];
      };

      pythonEnv = pkgs.python3.withPackages (ps: with ps; [
        numpy
        scipy
        matplotlib
      ]);

      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        extensions = [ "rust-src" "rust-analyzer" "clippy" ];
        targets = [ "wasm32-unknown-unknown" ];
      };

      texEnv = pkgs.texlive.combine {
        inherit (pkgs.texlive)
          scheme-basic
          latexmk
          amsfonts
          geometry
          graphics
          booktabs
          caption
          xcolor
          microtype
          mathpazo
          fancyhdr
          hyperref
          etoolbox;
      };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          rustToolchain
          pkgs.wasm-pack
          pkgs.nodejs_22
          pkgs.wrangler
          pythonEnv
          texEnv
          pkgs.zathura
          pkgs.basedpyright
        ];
      };
    };
}
