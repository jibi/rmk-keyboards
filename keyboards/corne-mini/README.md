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

## First flash

From the repository root, enter the Nix dev shell and build the Embassy
bootloader:

```sh
nix develop
cd rmk-boot
cargo make uf2-rp2040-8mb
```

Put each half into BOOTSEL mode and copy `rmk-boot-rp2040-8mb.uf2` to its
`RPI-RP2` drive. Then, from the repository root, build the keyboard firmware:

```sh
cd ..
cd keyboards/corne-mini
cargo make uf2
```

Flash `corne-mini-central.uf2` to the left half and
`corne-mini-peripheral.uf2` to the right half, each through BOOTSEL.

## Updating over USB

From `keyboards/corne-mini`, with both halves connected, run:

```sh
cargo make dfu-flash
```
