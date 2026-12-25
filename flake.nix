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

        # RMK cargo-make tasks often try to install llvm-tools via rustup.
        #
        # Nix already provides it, so fake rustup for this request instead of
        # patching each Makefile.toml.
        rustupShim = pkgs.writeShellScriptBin "rustup" ''
          if [ "$#" -ge 3 ] && [ "$1" = component ] && [ "$2" = add ] && [ "$3" = llvm-tools ]; then
            exit 0
          fi
          echo "This Nix shell provides llvm-tools; unsupported rustup command: $*" >&2
          exit 1
        '';
      in
      {
        default = pkgs.mkShell {
          packages = [
            rust
            rustupShim
            pkgs.flip-link
            pkgs.cargo-binutils
            pkgs.cargo-make
            pkgs.probe-rs-tools
            # build.rs compresses vial.json through the xz2 crate.
            pkgs.pkg-config
            pkgs.xz
            pkgs.libusb1
            pkgs.git
            pkgs.dfu-util
          ];
        };
      }
    ) inputs.nixpkgs.legacyPackages;
  };
}
