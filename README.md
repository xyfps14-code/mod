# z_custom_overrides

A Skyline plugin for Super Smash Bros. Ultimate.

## What it does

- **Dr. Mario**: forward air becomes a 270 degree spike.
- **Luigi**: neutral special (ground and air) and the fireball projectile are forced to vanilla behavior at High priority.

The plugin name starts with `z_` so it loads after other plugins and wins any override conflicts.

## Build

One-time setup:

```
cargo install cargo-skyline
cargo skyline install
```

Then, from this folder:

```
cargo skyline build --release
```

Output: `target/aarch64-skyline-switch/release/libz_custom_overrides.nro`

## Install

Copy the `.nro` to:

```
sd:/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/
```

On an emulator, `sd:` is the emulator's virtual SD card folder.

## Requirements in the game

- Skyline
- ARCropolis
- Smashline plugin (`libsmashline_plugin.nro`) in the same `plugins/` folder

## Debugging

`cargo skyline listen` shows the game's logs over the network (hardware only).
