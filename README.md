# BBKEmu —— BBK Electronic Dictionary Game Emulator

<p align="center">
  <img src="res/logo-banner.png" alt="BBKEmu" width="600">
</p>

<p align="center">
  <a href="https://AloysHF.github.io/BBKEmu/"><img src="https://img.shields.io/badge/Website-BBKEmu-E8553A?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/BBKEmu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/BBKEmu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/bbkemu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fbbkemu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/BBKEmu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/BBKEmu" alt="Release"></a>
  <a href="https://github.com/AloysHF/BBKEmu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/BBKEmu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_BBKEmu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_BBKEmu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3%2B-blue.svg" alt="License: GPLv3 or later"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

BBK (步步高) electronic dictionary game emulator written in Rust. Plays `.gam` game files from BBK A4980, A4988 and 5980 dictionaries, boots the firmware of the BBK 7980 study machine, the A100 下载王 and the BBK 6988, 9188, 9288, 9288S, 9288T, 9688, 9588 and 9388 dictionaries, and runs the T800 and T900 point-reading pens.

## Features

- **Complete 6502 CPU emulation** — using the mos6502 crate for accurate instruction execution
- **Bank-switched memory** — full memory map with flash, RAM, and ROM support
- **LCD display** — 159×96 monochrome framebuffer with ghosting effects
- **Device display** — code-drawn A4980 shell with live LCD and clickable keys (`--lcd-only` shows the LCD alone)
- **Keyboard input** — model-specific keyboard matrices and front-panel buttons
- **Audio system** — [A-series dictionary recordings](docs/9x88.md#a-series-speech), 7980 dual-channel PSG, S1C33 WAV decoding, 9188 dictionary PCM and JZ4740 AIC playback at 44.1 kHz, plus stereo PCM on T800 and T900
- **GAM file support** — loads BBK game files with automatic header parsing
- **Multiple models** — supports the BBK A4980, A4988 and 5980 dictionaries, the 7980 study machine, the A100 下载王 and the 6988, 9188, 9288, 9288S, 9288T, 9688, 9588 and 9388 dictionaries, and the T800 and T900 point-reading pens
- **5980** — [Longman dictionary lookup](docs/Standalone-Emulator.md#the-5980-dictionary), clickable device keys and GAM cards
- **7980 study machine** — 65C02 core, 512 KiB NOR firmware, 128 KiB SRAM, 64 MiB NAND, a 240×120 four-shade panel and its 64-contact key matrix, drawn from the same measured shell pipeline
- **A100 下载王** — 6502-compatible core with a paged bank controller, 8 MiB program ROM, 2 MiB flash, 32 KiB RAM, a 160×96 monochrome panel and the full QWERTY/calculator keyboard
- **9688** — JZ4740 recovery boot and a 240×320 colour touch panel. The V2.32 recovery package boots directly to the desktop and supports four-way steering in firmware games. See [firmware setup](docs/9x88.md#9688).
- **6988** — S1C33 firmware, 240×160 grayscale LCD, keyboard and Longman dictionary lookup. See [CD setup](docs/9x88.md#6988).
- **9188** — big-endian MIPS and MIPS16, four-shade LCD and FAT16 recovery data. Press 8 on the V1.12 desktop to open Entertainment. See [firmware setup](docs/9x88.md#9188).
- **9288 / 9288S / 9288T** — S1C33L05, landscape and portrait grayscale LCDs, keyboard and touch input, NAND boot. The [9288T panel](docs/9x88.md#9288t) supports Shift combinations, separate page and arrow keys, LCD adjustments and power cycling. Empty tabs on a programmer dump need the [9288T recovery files](docs/9x88.md#9288t).
- **9588 / 9388 dictionary** — JZ4740 (MIPS32) core, 528 MiB NAND image, 240×320 RGB565 colour panel, seven-key shell and a touch panel on the 9588, booting the stock firmware through BootROM and U-Boot; each model has its own measured device skin
- **T800 / T900 point-reading pens** — XBurst (MIPS32) board at 336 MHz, portrait 240×320 and landscape 320×240 colour touch panels, keypad expander and key matrix, copy-on-write book volumes, photo-backed shells with clickable keys and book pages, calibrated 54×72 grids for both models, touch strokes, optional microphone input, buffered speech playback, T900 volume control and scheduled wake-up, automatic settings and pet saves, accelerated bitmap drawing and IPU frame conversion. See [firmware setup](docs/9x88.md#t800--t900).
- **RetroArch integration** — libretro core for use with RetroArch frontend
- **Browser support** — WebAssembly core for EmulatorJS, no install required
- **Developer tools** — debugger with breakpoints, watchpoints, and syscall logging
- **Save states** — serialization support for save/load functionality

## Requirements

Emulated models require their own firmware. Missing firmware is a startup
error. The standalone app also offers [shell previews](docs/Standalone-Emulator.md#shell-previews)
for models without an emulated board.

- **4.BIN** — Four 4 MiB dictionary banks in a single 16 MiB file, required for 5980 and for dictionary lookup on 4980/4988
- **A.BIN**, **C.BIN** and **shared/speech.pcm** — [original dictionary recordings and playback setup](docs/9x88.md#a-series-speech)
- **8.BIN** — Font ROM (2 MiB), A-series
- **E.BIN** — OS ROM (2 MiB), A-series
- **nor.bin** — NOR firmware (512 KiB), 7980
- **nand.bin** — NAND image (optional), 7980
- **nand.bin** — NAND image (528 MiB, whole system), 9588 / 9388
- **rom.bin** — Program ROM (8 MiB), A100
- **flash.bin** — Flash image (2 MiB), A100
- **ram.bin** — Initial RAM image (32 KiB), A100
- **sec0_kernel.bin, sec1_mplayer.bin, sec2_engine.bin** — linked kernel and overlays, T800 / T900
- **disk_*.img** — optional FAT16 book volumes, T800 / T900

These files are not distributed with the emulator and must be obtained
separately. Every frontend reads them from the same fixed location below its
system directory, with strictly case-sensitive names:

```
system/
└── bbkemu/
    ├── shared/speech.pcm   (optional)
    ├── 4980/
    │   ├── 8.BIN
    │   └── E.BIN
    ├── 4988/
    │   ├── 8.BIN
    │   └── E.BIN
    ├── 5980/
    │   ├── 4.BIN
    │   ├── 8.BIN
    │   └── E.BIN
    ├── 7980/
    │   ├── nor.bin
    │   └── nand.bin     (optional; a blank chip is formatted on boot)
    ├── 6988/nand.bin
    ├── 9188/kernel.bin
    ├── 9188/disk.img
    ├── 9288/nand.bin
    ├── 9288S/nand.bin
    ├── 9288T/nand.bin
    ├── 9688/kernel.bin
    ├── 9688/nand.bin
    ├── 9588/
    │   └── nand.bin
    ├── 9388/
    │   └── nand.bin
    ├── A100/
    │   ├── rom.bin
    │   ├── flash.bin
    │   └── ram.bin
    ├── T800/
    │   ├── sec0_kernel.bin
    │   ├── sec1_mplayer.bin
    │   ├── sec2_engine.bin
    │   └── disk_*.img       (optional)
    └── T900/
        ├── sec0_kernel.bin
        ├── sec1_mplayer.bin
        ├── sec2_engine.bin
        └── disk_*.img       (optional)
```

The model is selected with `--model` (standalone), the `bbkemu_model` core
option (RetroArch, RetroDroid) or the firmware archive layout (EmulatorJS).
See the [firmware migration and packing guide](docs/Firmware.md) for the source-only ROM tool, shared speech bank and save paths. All frontends use the same image names.

Device saves default to `saves/bbkemu/<model>/` beside the system directory. Override the root with `--save-dir DIR`. Move existing dictionary flash, states and point-reader settings here. GAM states stay beside the game.

The A-series runs `.gam` game cards. The A100, 6988, 7980, 9188, 9288, 9288S, 9288T, 9688, 9588, 9388, T800 and T900 have no card slot:
they boot their own firmware and load their applications from the firmware
folder, NAND or book volumes, so they are started without a game argument.

The NAND image is what decides which 7980 titles exist. A stock chip carries the
built-in programs (自建词库, 背诵浏览, 英语世界, 科学计算, the games) but not the
dictionaries themselves: those are sold as downloads, so menu entries such as
郎文当代 answer `open file error` and the 背诵 category answers 您需要下载字典数据
until their data is installed. That is the firmware's own behaviour, not a
missing feature of the emulator — the download path it would use is a serial
transfer the core does not implement yet.

## Usage

### Standalone Mode

Download the latest binary from the [Releases](https://github.com/AloysHF/BBKEmu/releases) page.

Running `bbk-emu` without any arguments opens a GUI launcher (pick model,
firmware directory and `.gam` file, or drag them in; preview and copy the
equivalent command line, and add extra CLI arguments via a picker with
completions and live validation). Passing any argument keeps the command-line
behaviour below unchanged.

The basic usage is listed below, but there are many more options for controlling the behavior of the emulator. See the [Standalone Emulator](docs/Standalone-Emulator.md) documentation for the full list of options.

```bash
# Basic usage (firmware in ./system/bbkemu/4980/)
bbk-emu game.gam

# Start the 5980 dictionary or run a GAM card
bbk-emu --model 5980 --system-dir /path/to/system
bbk-emu --model 5980 --system-dir /path/to/system game.gam

# Preview a shell without firmware
bbk-emu --model 5988

# Another firmware root or model
bbk-emu game.gam --system-dir /path/to/system --model 4988

# With common options
bbk-emu game.gam --scale 4 --fullscreen --model 4980

# Headless mode for testing
bbk-emu game.gam --frames 100 --output screenshot.png

# No game: boot the stock firmware as the dictionary it is
bbk-emu --system-dir /path/to/system --model 4988

# A100 下载王 firmware (rom.bin, flash.bin and ram.bin in bbkemu/A100/)
bbk-emu --system-dir /path/to/system --model A100

# The 7980 study machine boots its own firmware (no game card)
bbk-emu --system-dir /path/to/system --model 7980

# Boot the 6988 with the packed CD image
bbk-emu --system-dir /path/to/system --model 6988 --save-dir saves

# Start the 9688 with its packed recovery images
bbk-emu --system-dir /path/to/system --model 9688

# Boot the 9288 and keep modified NAND blocks in a separate directory
bbk-emu --system-dir /path/to/system --model 9288 --save-dir saves

# The 9588 dictionary boots its NAND image (no game card)
bbk-emu --system-dir /path/to/system --model 9588

# The 9388 dictionary boots its NAND image (no game card)
bbk-emu --system-dir /path/to/system --model 9388

# The T800 and T900 point-reading pens boot their linked firmware
bbk-emu --system-dir /path/to/system --model T800
bbk-emu --system-dir /path/to/system --model T900 --save-dir saves --microphone

# With the emulator closed, import a book into the save overlay and list drive A
bbk-emu --system-dir /path/to/system --model T900 --save-dir saves --import-book "English.bin"
bbk-emu --system-dir /path/to/system --model T900 --save-dir saves --list-books
```

**Keyboard shortcuts:** `F1` Power off/on | `F5` Save state | `F8` Load state | `F12` Screenshot | `Escape` Exit

On the A100 the function keys follow the legends printed on the device instead (see [the A100 section](docs/Standalone-Emulator.md#the-a100-下载王)).

### RetroArch Mode (Desktop: Windows / Linux / macOS)

BBKEmu can be used as a libretro core with RetroArch, allowing you to play BBK games with RetroArch's features like shaders and save states.

**Install the core** — choose one of the following methods:

- **Online Updater**: Open RetroArch → **Main Menu → Online Updater → Core Downloader** → select **BBKEmu**
- **Manual**: Download the core from the [Releases](https://github.com/AloysHF/BBKEmu/releases) page, copy `bbkemu_libretro.dll` (or `.so`/`.dylib`) to RetroArch's `cores/` directory, and `bbkemu_libretro.info` to the `info/` directory

**Load the core in RetroArch:**

1. Open RetroArch
2. Select "Load Core" → "BBKEmu"
3. Select "Load Content" and choose a `.gam` game file, or start the core without content to boot the selected model's firmware
4. ROM files should be placed in `system/bbkemu/<model>/` (e.g., `system/bbkemu/4980/`), and the matching model selected in *Quick Menu → Core Options*. In the default device shell view, mouse or touch clicks on the drawn buttons (including the bottom keyboard) press the corresponding keys.

#### RetroArch on Android

The libretro core also runs on Android and can be reused by most Android
RetroArch-based frontends. See [Android Libretro Core](docs/Android-Libretro-Core.md)
for install and build instructions.

#### RetroArch on iOS

The libretro core also runs on iOS (iPhone / iPad). iOS currently requires manual core injection — see
[iOS Libretro Core](docs/iOS-Libretro-Core.md) for install and build instructions.

#### Browser (EmulatorJS)

The core also runs in the browser through [EmulatorJS](https://emulatorjs.org).
Open the [online player](https://AloysHF.github.io/BBKEmu/play.html), choose a
`.gam` game and a firmware ZIP containing `8.BIN` and `E.BIN`, and it starts
in the page. Files are read locally by the browser and are not uploaded.

Every nightly publishes `bbkemu-emulatorjs.zip` for self-hosting. See
[EmulatorJS Core](docs/EmulatorJS-Core.md) for the bundle layout, firmware
setup and build instructions.

#### Supported Features

- ✅ Video output (RGB565 pixel format)
- ✅ Audio output (7980 PSG, S1C33 WAV, 9188 PCM, JZ4740 AIC, T800/T900 PCM)
- ✅ Input handling (keyboard mapping)
- ✅ Game loading (.gam files)
- ✅ Save states
- ✅ LCD orientation option (portrait/landscape)
- ✅ Device shell (full keyboard) option and L3 toggle
- ✅ CPU/Timer clock rate adjustment
- ✅ SRAM support (flash memory)
- ✅ Cheat codes support

All selectable models support video and input. Dictionary pronunciation has been verified on the 4980, 4988, 5980, 6988, 9188, 9288, 9288S and 9288T.
Open a word entry and use 发音 or the speaker icon. The 9288T needs the V1.5
recovery files. A-series speech requires [additional data](docs/9x88.md#a-series-speech).
The A100 has no audio model. T800 and T900 playback preserves stereo PCM. Save states,
cheats and CPU/timer rate options are available on the A-series only.

#### Core Options

Configurable from RetroArch's *Quick Menu → Core Options* (device shell,
LCD orientation, CPU/Timer clock rate, key repeat interval). Press **L3** to
toggle between the full device shell and the LCD-only view. See [RetroArch Core](docs/RetroArch-Core.md) for the full list.

#### RetroPad Button Mapping

| RetroPad Button | BBK Key | Action |
|----------------|---------|--------|
| D-Pad Left | Left | Navigate left |
| D-Pad Right | Right | Navigate right |
| D-Pad Up | Up | Navigate up |
| D-Pad Down | Down | Navigate down |
| A | Enter | Confirm |
| B | Exit | Back / Cancel |

## Building

Requires [Rust](https://www.rust-lang.org/tools/install) (stable).

### Standalone Mode (Default)

```bash
cargo build -p bbkemu --release
cargo run -p bbkemu --release -- game.gam
```

The binary is produced at `target/release/bbk-emu` (or `bbk-emu.exe` on Windows).

### Libretro Core (for RetroArch)

```bash
cargo build -p bbkemu-libretro --release
```

Cargo names the cdylib after its lib target, so this produces `bbkemu.dll`
on Windows (`libbbkemu.so` on Linux, `libbbkemu.dylib` on macOS) under
`target/release/`. Rename it to `bbkemu_libretro.<ext>` before dropping it into
RetroArch's `cores/` directory.

For Android cross-compilation, see [Android Libretro Core](docs/Android-Libretro-Core.md).
For iOS, see [iOS Libretro Core](docs/iOS-Libretro-Core.md).

### EmulatorJS Core (WebAssembly)

The browser build needs a nightly toolchain, emsdk and p7zip. The prebuilt std
must be rebuilt with `panic=abort` so Binaryen's Asyncify pass does not abort on
wasm exception handling:

```bash
cargo build -p bbkemu-libretro --target wasm32-unknown-emscripten \
  --profile wasm-release -Zbuild-std=std,panic_abort
scripts/build-emulatorjs-core.sh
```

The bundle is written to `out/bbkemu-emulatorjs.zip`. See
[EmulatorJS Core](docs/EmulatorJS-Core.md) for details.

## Testing

Run the unit tests:

```bash
cargo test --workspace
```

There is also a smoke test that loads every available game, runs it for a number
of frames, and checks that the emulator neither panics nor produces a blank
frame. It needs the (non-distributed) game assets, so it is `#[ignore]`d by
default and run on demand:

```bash
# Uses <repo>/tmp/bbk_game by default, or set BBK_GAME_DIR
cargo test -p bbkemu-core --test smoke -- --ignored --nocapture
```

## Architecture

```
crates/
├── bbkemu-core/               # Platform-independent emulator engine (library)
│   └── src/
│       ├── lib.rs             # Crate root (module declarations)
│       ├── emulator.rs        # A-series orchestrator
│       ├── machine.rs         # Model-neutral handle over either board
│       ├── cpu.rs             # 6502 CPU wrapper (mos6502 crate)
│       ├── memory.rs          # Memory bus with bank switching
│       ├── lcd.rs             # Model-neutral panel frame (size + shades)
│       ├── input.rs           # Keyboard input handling
│       ├── audio.rs           # Audio tone generation and shared PCM resampler
│       ├── font.rs            # Font rendering
│       ├── font_data.rs       # Built-in font bitmap data
│       ├── gam.rs             # GAM file loader and parser
│       ├── model.rs           # BBK model definitions (A4980, A4988, 5980, 6988, 7980, 9188, 9288, 9288S, 9288T, 9688, 9588, 9388, A100, T800, T900)
│       ├── bbk7980/           # 65C02 board: bus, LCD, NAND, key matrix
│       ├── a100/              # A100 board: paged bus, flash, LCD, key ring
│       ├── s1c33/            # S1C33 CPU and peripherals
│       ├── bbk9588/           # JZ4740 board: MIPS core, SoC, NAND boot (9588/9388), point-reading traps (T800/T900)
│       ├── debug.rs           # Debugger with breakpoints and watchpoints
│       └── save.rs            # Save state serialization
├── bbkemu/                    # Standalone binary (-> bbk-emu)
│   └── src/
│       └── main.rs            # Window loop and CLI frontend
├── bbkemu-libretro/           # libretro cdylib (-> bbkemu_libretro.{dll,so,dylib})
│   └── src/
│       └── lib.rs             # libretro API implementation
└── bbkemu-rom-tool/       # ROM analysis tool
    └── src/
        └── main.rs            # OS ROM analyzer
```

## How It Works

BBK games are compiled 6502 machine code running on the BBK dictionary hardware.
The emulator executes the actual OS ROM code (E.BIN) and font ROM (8.BIN) to
provide the runtime environment for games:

```
Game → JSR to OS address → Execute OS ROM code → Hardware emulation
```

The 6502 CPU executes instructions from the memory-mapped ROM, while the
emulator provides hardware register emulation for LCD, keyboard, audio, and
timers.

The 7980 is a different machine and does not run `.gam` cards: a 65C02 executes
the NOR firmware with its program and data windows relocated by the PRR and DRR
registers, its SRAM, I/O and 64-contact key matrix are mapped alongside a NAND
window, and the panel is decoded as two-bit grey rather than as one bit per
pixel. Frontends address both families through the same handle, so display,
input and the main loop stay model-neutral.

The 9388, 9588 and 9688 use a MIPS32 interpreter and a 240×320 colour panel.
The 9388 and 9588 boot from NAND. The 9688 starts the recovery kernel.
The T800 and T900 run their linked RTOS kernel on the same XBurst core with a
keypad expander or matrix and a colour touch panel; NAND, settings and overlay
loads are serviced by host traps and written to copy-on-write volumes.
Without `sysinfo.bin`, tap the four corner crosses to calibrate the LCD.
In full-shell mode, the libretro pointer can press bezel keys on both models.
The T800 bezel shortcuts open phonetics, the dictionary and a knowledge game.
Desktop playback uses a shorter 40 ms buffer for T900 22,050 Hz mono speech.
The T900 firmware can start AVI lessons and IWF animations with audio.
For scheduled listening, keep the emulator running after switching off the
virtual device. Interactive sessions initialize the clock to UTC+8.
Recognized player builds accelerate drawing, IWF scanline updates and floating-point routines.
Complex animations can still run behind real time.
See [media test coverage](docs/9x88.md#t900-media-playback).
The core advances peripherals at hardware events and register accesses,
keeping the 60 Hz panel clock running while the CPU waits for an interrupt.
Keyboard and RetroPad directions can overlap with other panel buttons.
On recognized kernels it batches SDRAM drawing loops to improve in-game
motion. See [JZ4740 timing and limitations](docs/9x88.md#9388-9588-and-9688-game-timing).

## Game Compatibility

Start without a card to play firmware games. See the
[model-specific launch steps and gameplay checks](docs/GAME-COMPATIBILITY.md#firmware-games),
including Eros方块 on the 4980, 4988 and 5980.

Game resources can be downloaded from [Baidu Netdisk](https://pan.baidu.com/s/1xazePiM1d9Nxhxz23UL4zA?pwd=aloy).

For detailed game list with screenshots and compatibility status, see [Game Compatibility](docs/GAME-COMPATIBILITY.md).

## Contribute

Contributions are welcome! Whether you're interested in fixing bugs, adding features, improving documentation, or testing game compatibility, we'd love your help. See [CONTRIBUTING.md](docs/CONTRIBUTING.md) for details.

## Acknowledgments

Some code is based on gam4980 and BBK-simulator, and this project relies heavily on mos6502 for accurate 6502 CPU emulation. Thanks to all related developers for their contributions.

- [gam4980](https://codeberg.org/iyzsong/gam4980)
- [BBK-simulator](https://gitee.com/BA4988/BBK-simulator)
- [mos6502](https://crates.io/crates/mos6502)

## License

This project is licensed under the [GNU General Public License v3.0 or later](LICENSE).
