# Android Libretro Core

BBKEmu also runs as a libretro core on Android, allowing you to play BBK electronic dictionary games on Android devices via RetroArch-based frontends.

## Install in RetroArch on Android

### Via Online Updater (Recommended)

The easiest way is to download the core directly from RetroArch's built-in Online Updater:

1. Open RetroArch
2. Go to **Main Menu → Online Updater → Core Downloader**
3. Find and select **BBKEmu**, wait for the download to complete
4. Go back to **Main Menu → Load Core** — the BBKEmu core should appear

To update an installed core:

1. Open RetroArch
2. Go to **Main Menu → Online Updater → Update Installed Cores**

### Manual Installation (Alternative)

If the Online Updater is not available, you can install the core manually:

1. **Download** `bbkemu-android-libretro.tar.gz` from the
   [Releases](https://github.com/AloysHF/BBKEmu/releases) page. It
   contains `bbkemu_libretro_android.so` for the `arm64-v8a`,
   `armeabi-v7a`, `x86` and `x86_64` ABIs.
2. **Install the core**: copy the `bbkemu_libretro_android.so` matching
   your device's ABI (most modern devices are `arm64-v8a`) into RetroArch's
   `cores/` directory (typically
   `/storage/emulated/0/RetroArch/cores/` or the app's internal `cores/` path),
   and copy `bbkemu_libretro.info` into RetroArch's `info/` directory.
3. **Load** the core and content the same way as on desktop.

## Building the Android core locally

Building for Android requires the [Android NDK](https://developer.android.com/ndk)
and [`cargo-ndk`](https://github.com/bbqsrc/cargo-ndk):

```bash
cargo install cargo-ndk
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
export ANDROID_NDK_HOME=/path/to/android-ndk

# Build all four ABIs (artifacts land in target/<triple>/release/)
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86 -t x86_64 --platform 21 \
  build -p bbkemu-libretro --release
```

Each ABI produces `libbbkemu.so`; rename it to
`bbkemu_libretro_android.so` when installing into RetroArch on Android.
The CI release workflow performs this packaging automatically.

## RetroDroid

The same core ships inside [RetroDroid](https://github.com/AloysHF/RetroDroid),
the all-in-one Android app for this emulator family. RetroDroid loads the
`lib*.so` directly (no RetroArch required) and reads the neighbouring
`android.json` for the system profile: display names, content extensions,
virtual-controller preset, firmware requirements and orientation.

### Firmware setup

Start without a game to boot any listed model. Only the 4980, 4988 and 5980
also accept `.gam` cards. Use the exact filenames and model case below.
RetroDroid copies the listed files from `BIOS/bbk/<model>/` to
`bbkemu/<model>/` in the core's private system directory.

| Model | Files in the model folder |
| --- | --- |
| 4980, 4988 | `8.BIN`, `E.BIN` |
| 5980 | `4.BIN` (16 MiB), `8.BIN` and `E.BIN` (2 MiB each) |
| 6988 | `6988.nand` |
| 7980 | `syscode.bin`, optional `nand.bin` |
| 9188 | `9188_OS2.abs`, `9188.img` |
| 9288, 9288S, 9288T, 9388, 9588 | The model's own `nand.bin` |
| 9688 | JZ4740 `C100.bin`, `9688.nand` |
| A100 | `A100.ROM` (8 MiB), `FLASH.ROM` (2 MiB), `RAM.ROM` (32 KiB) |
| T800, T900 | `sec0_kernel.bin`, `sec1_mplayer.bin`, `sec2_engine.bin`, optional `sysinfo.bin` and `disk_*.img` |

For the 6988, 9188 and 9688, first install the original
[recovery files](9x88.md) under your desktop system directory.
RetroDroid synchronizes individual files. Use the standalone emulator
to convert each recovery tree into the same disk image the core uses
in memory. Run the command for each model you own.

```sh
bbk-emu --model 6988 --system-dir system --export-retrodroid output
bbk-emu --model 9188 --system-dir system --export-retrodroid output
bbk-emu --model 9688 --system-dir system --export-retrodroid output
```

Copy the generated model folders from `output/` to `BIOS/bbk/` on the
device. Export creates a new folder per model and refuses to overwrite
an existing one. It leaves the original files untouched and excludes
save overlays. For models using `nand.bin`, copy the dump directly to
its model folder. The single-file picker can assign the same basename
to multiple models.

### Core behavior

- The core reads firmware from the system directory supplied by the host.
  Original recovery directories take precedence over converted images.
  RetroArch on Android can use the [desktop layout](RetroArch-Core.md).
- Saves and in-game files go to the directory answered by
  `RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY`; the content path itself may be a
  disposable copy in the app cache.
- Load failures are reported with `RETRO_ENVIRONMENT_SET_MESSAGE` and the log,
  never as a silent `false`.
- Panics are caught at the C ABI boundary, so a bad frame cannot kill the host.
- A-series save states carry a `BBKS` magic header plus a format version; states from
  another version are rejected instead of being misread.
- Cores are linked with 16 KB page alignment for Android 15 devices.

## Core Options

BBKEmu on Android supports the same core options as the desktop libretro core. See [RetroArch Core](RetroArch-Core.md) for details.

## Troubleshooting

### Core does not appear in RetroArch

- Verify `bbkemu_libretro_android.so` is in the `cores/` directory
- Verify `bbkemu_libretro.info` is in the `info/` directory
- Restart RetroArch after installing

### Games do not load

- Ensure ROM files (`8.BIN`, `E.BIN`) are placed in the model directory the
  frontend uses (`system/bbkemu/4980/` for the default A4980 model,
  `system/bbkemu/4988/` for A4988). For the 5980, also include `4.BIN`
  alongside the other two ROMs in `system/bbkemu/5980/`.
- For a firmware-only launch, confirm the selected model has all files
  listed under [firmware setup](#firmware-setup).
- Check that the game file is a valid `.gam` format
- Enable debug logging via core options to see detailed error messages
