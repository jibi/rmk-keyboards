# rmk-banime40

My RMK firmware port for the [Banime40](https://github.com/ChrisChrisLoLo/banime40/) keyboard.

This firmware targets the wired 4×10 Banime40 with an RP2040 Pro Micro
controller that follows QMK's `rp2040_ce` pinout. It's built with
[RMK](https://rmk.rs) and the [Embassy](https://embassy.dev) async embedded Rust
ecosystem.

It supports live keymap editing in [Vial](https://get.vial.today/). The default
keymap in [`keyboard.toml`](keyboard.toml) adapts a Corne layout with home-row
modifiers and thumb layer-taps.

## Building

From the project directory, enter the Nix dev shell and build the firmware.

```sh
nix develop
cargo make uf2
```

The task builds the release firmware and writes `rmk-banime40.uf2` in the
project directory.

## Flashing

Put the controller into BOOTSEL mode. If this RMK firmware is already installed,
you can hold the top-left key while connecting USB instead.

Copy `rmk-banime40.uf2` to the `RPI-RP2` drive.

To change the keymap after flashing, open Vial. When prompted to unlock the
keyboard, hold the top-left and top-right keys.
