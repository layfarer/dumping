{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      # The lab builds with -m32, so an x86_64 Linux host is required.
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      rust = pkgs.rust-bin.stable.latest.default.override {
        targets = [ "i686-unknown-linux-gnu" ];
      };
    in
    {
      # multiStdenv provides a gcc that supports -m32.
      devShells.${system}.default = pkgs.mkShell.override { stdenv = pkgs.multiStdenv; } {
        packages = [ rust pkgs.gnumake pkgs.gdb ];
      };
    };
}
