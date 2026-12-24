# rmk-corne-mini

My RMK firmware port for the [Keebart Corne](https://keebart.com/products/corne) keyboard.

This firmware targets the wired mini versions of the Corne, with 20 keys and an
integrated RP2040 controller on each half. The left half acts as the central
and communicates with the right half over the USB-C split connection. It's built
with [RMK](https://rmk.rs) and the [Embassy](https://embassy.dev) async embedded
Rust ecosystem.

It supports live keymap editing in [Vial](https://get.vial.today/). The default
keymap in [`keyboard.toml`](keyboard.toml) uses home-row modifiers and thumb
layer-taps.

## Building

From the project directory, enter the Nix dev shell and build the firmware.

```sh
nix develop
cargo make uf2
```

The task builds the release firmware and writes two UF2 files in the project
directory:

- `corne-mini-central.uf2` for the left half.
- `corne-mini-peripheral.uf2` for the right half.

## Flashing

Put each half into BOOTSEL mode separately.

Copy the matching UF2 file to its `RPI-RP2` drive. Once both halves are flashed,
reconnect them and plug the computer into the left half.
