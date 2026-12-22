# Portions copyright (c) 2026 atvari GmbH
# based on https://github.com/atvari-eu/rmk-zsa-planck-ez/blob/main/flake.nix
{
  description = "RMK firmwares";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs: {
    devShells = builtins.mapAttrs (
      _system: basePkgs:
      let
        pkgs = basePkgs.extend inputs.rust-overlay.overlays.default;
        rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      in
      {
        default = pkgs.mkShell {
          packages = [
            rust
            pkgs.flip-link
            pkgs.cargo-binutils
            pkgs.cargo-make
            pkgs.probe-rs-tools
            # build.rs compresses vial.json through the xz2 crate.
            pkgs.pkg-config
            pkgs.xz
            pkgs.libusb1
            pkgs.git
          ];
        };
      }
    ) inputs.nixpkgs.legacyPackages;
  };
}
