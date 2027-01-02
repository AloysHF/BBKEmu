# Standalone Emulator

This guide covers installing and running the standalone `bbk-emu` binary,
loading games, keyboard controls, cheats, display options, and every
command-line option.

## Installation

Download the latest standalone binary for your platform from the
[Releases](https://github.com/AloysHF/BBKEmu/releases) page.

You can also build it from source:

```bash
cargo build -p bbkemu --release
```

The binary is produced at `target/release/bbk-emu` (`.exe` on Windows).

## Loading Games

The standalone emulator accepts `.gam` files. Firmware is required and read
from a fixed, case-sensitive location below the system directory:

```
<system-dir>/
└── bbkemu/
    ├── shared/speech.pcm   # optional
    ├── <model>/          # 4980 or 4988
    │   ├── 8.BIN
    │   └── E.BIN
    ├── 5980/
    │   ├── 4.BIN
    │   ├── 8.BIN
    │   └── E.BIN
    ├── 7980/
    │   ├── nor.bin
    │   └── nand.bin      # optional
    ├── 6988/nand.bin
    ├── 9188/kernel.bin
    ├── 9188/disk.img
    ├── 9288/nand.bin
    ├── 9288S/nand.bin
    ├── 9288T/nand.bin
    ├── 9688/kernel.bin
    ├── 9688/nand.bin
    ├── 9588/
    │   └── nand.bin      # whole system
    ├── 9388/
    │   └── nand.bin      # whole system
    ├── A100/
    │   ├── rom.bin
    │   ├── flash.bin
    │   └── ram.bin
    ├── T800/
    │   ├── sec0_kernel.bin
    │   ├── sec1_mplayer.bin
    │   ├── sec2_engine.bin
    │   └── disk_*.img    # optional FAT16 book volumes
    └── T900/
        ├── sec0_kernel.bin
        ├── sec1_mplayer.bin
        ├── sec2_engine.bin
        └── disk_*.img    # optional FAT16 book volumes
```

`--system-dir` defaults to `system`, so the layout above relative to the
current directory is enough:

```bash
# Firmware in ./system/bbkemu/4980/
bbk-emu path/to/game.gam

# Another firmware root and model
bbk-emu path/to/game.gam --system-dir /path/to/system --model 4988
```

### The 5980 dictionary

Place the three 5980 ROMs in `bbkemu/5980/` under your system directory.
Use the 2 MiB font ROM (`8.BIN`), 2 MiB OS ROM (`E.BIN`) and 16 MiB
dictionary ROM (`4.BIN`). For `4.BIN`, concatenate the four 4 MiB dumps
of the 0x400000–0x7FFFFF window in port B bank order 0, 1, 2, 3.
The same three files are required for games.

```sh
bbk-emu --model 5980 --system-dir /path/to/system
bbk-emu --model 5980 --system-dir /path/to/system path/to/game.gam
```

On a fresh boot, leave 否 (No) selected at 要清内存吗? and press Enter.
After initialization, press Enter to dismiss the animation. Choose
朗文双解 or click 双解, type an English word and press Enter for its
definition. Page Down scrolls the result. For pronunciation, install the
[A-series speech bank](9x88.md#a-series-speech) and click 发音.

### Preview-only models

The standalone app can display the 3288, 3289, 3680, 3980, 3988,
4668, 4680, 5988, 6980, 717, 739, 757, 758, 759, 767, 768 and 777 without firmware. For example, run the following
from the repository root.

```sh
cargo run --release -p bbkemu -- --system-dir tmp/roms -m 5988
bbk-emu -m 5988 --screenshot 5988.png
```

By default the window shows the whole device with the model number and
“当前机型未实际支持” (emulation unavailable) on the screen. The keys highlight
when pressed. On the A4988, the centre of the directional pad and the Enter key
both send Enter and highlight together. There is no running CPU, game loading,
or save data. F12, `--frames` and `--screenshot` capture the whole device at the
selected scale.

`--lcd-only` shows only the screen at the selected scale. For a preview-only
model the notice itself is drawn as the screen at the panel size (159×96)
multiplied by `--scale`; the window, F12, `--frames` and `--screenshot` all use
that screen image. Emulated models still require their firmware with
`--lcd-only`.

`--shell-only` skips firmware and emulation for every model and draws only the
device shell with a blank glass. F12, `--frames` and `--screenshot` capture the
whole shell at `--scale`. It cannot be combined with `--lcd-only`, and
emulation-only options (`--save-dir`, `--cpu-rate`, `--timer-rate`, `--cheat`)
are ignored. A GAME argument is rejected.

When no mode flag is given, preview mode is limited to the models listed above.
A missing firmware file on an emulated model still produces a startup error
unless `--shell-only` is passed.

To compare a shell with its reference photo, capture a `--shell-only` PNG at
`--scale 8` (1200 pixels high) and run the comparison script. The script needs
Pillow and NumPy. Run these commands from the repository root with the output
directories already created.

```sh
bbk-emu -m 3288 --scale 8 --shell-only --screenshot tmp/work/render/3288.png
python scripts/gen-shell-compare.py --render-dir tmp/work/render --out-dir tmp/work/shell-compare 3288
```

The sheet header and terminal report the same mean absolute error (MAE) over a
device-normalised canvas 1200 pixels high whose width follows the reference
box's aspect ratio. The reference is cropped to its alpha bounding box and
fills the canvas; the render is cropped to its non-background bounding box and
contained, never stretched, inside the canvas. The render must give a device
box at least 1200 pixels high (`--scale 8`; rounded edges may trim a few
pixels). Changing `--height` only resizes the displayed panels. A shell is
accepted at an MAE below 17 with a visual match; see
[Device Shells](Device-Shells.md) for the full guide to adding a model,
reference photo requirements and skin drawing conventions.

The reference photos in `res/` are cropped tight to the device silhouette with
a binary, shadow-free alpha channel and their natural orientation. The skin
already draws every shell into the device box declared in `SkinSpec::device`
(`code_skin::BODY_*` for the measured shells), so a `--shell-only` PNG is the
device crop itself. The A100 shell is drawn from raster primitives — its broad
metal sheen comes from quadratic surfaces fitted to the reference photo — while
the T800 and T900 shells are photo-backed: they embed the normalised `res/`
photo and place it at their device box in the original source space, so the
measured key and glass coordinates stay aligned. A unit test keeps each
declared device box within 1% of its reference photo's aspect ratio, so
normalising both sides to the device box maps device to device without
stretching.

### The 7980 study machine

The 7980 has no game-card slot: it boots its own firmware and runs the
applications stored in NAND. Start it without a `GAME` argument, and select it
with `--model 7980`:

```bash
bbk-emu --system-dir /path/to/system --model 7980
```

`nor.bin` (512 KiB) is the NOR firmware and is required. `nand.bin` is
optional — leave it out and the firmware formats the blank chip itself. If the
argument is given, the emulator stops with an error rather than pretending the
7980 could read a `.gam` card.

What the machine can do depends on the NAND image it boots. A stock chip holds
the built-in programs — 自建词库, 背诵浏览, 英语世界, 科学计算, 名片, 课程表 and
the games — but not the dictionaries, which BBK sold as downloads. Without them
the dictionary entries answer `open file error`, and the 背诵 and 语法 categories
answer 您需要下载字典数据. That is the firmware's own verdict on its content, and
the serial download path that would fill the gap is not emulated.

The 7980 has no save state and no cheat engine yet, so `F5`, `F8` and
`--cheat` do not apply to it; the `--cpu-rate` and `--timer-rate` options are
A-series only as well. Its two-channel PSG plays through the same audio output.

### The A100 下载王

The A100 has no game-card slot: it boots its own firmware from three images
placed in `bbkemu/A100/`: `rom.bin` (8 MiB program ROM), `flash.bin` (2 MiB
flash) and `ram.bin` (32 KiB initial RAM). Start it without a `GAME` argument:

```bash
bbk-emu --system-dir /path/to/system --model A100
```

On a fresh boot the firmware asks 要清内存吗?; press Y twice to confirm and
clear the memory (the firmware's own flash erase and self-check then run), or
N to keep it and pass through the Windows XP boot splash. After the landscape
splash, press a key (for example Enter) to open the main menu. The device
shell is drawn from raster primitives fitted to the A100's reference photo,
with every printed key clickable; RESET restarts the board, and changes the
firmware makes to its flash chip are stored in the save directory as
`flash.bin` when the emulator exits.

The A100's host keyboard follows the legends printed on the device:

| Key | Action |
| --- | --- |
| F1 | 帮助 |
| F2 | 复位 (RESET) |
| F3 | 开关 |
| F4 / F6 | 英汉 / 汉英 |
| F7 | 目录 |
| F8 | 名片 |
| F9 | 插入 |
| F10 | 删除 |
| F11 | 修改 |
| F12 | 查找 |
| Escape / Backspace | 跳出 |
| Ctrl | 中英数 |
| Caps Lock | 输入法 |
| Shift | Shift |
| Enter | 输入 |
| Page Up / Page Down | 上翻页 / 下翻页 |
| Digits 1-9 | the digit printed on the matching letter key (B1, N2, M3, G4, H5, J6, T7, Y8, U9) |
| 0 | 符号 |
| Arrow keys | cursor keys |

While the A100 is selected, F8, F12 and Escape go to the device instead of
the frontend's load-state, screenshot and exit shortcuts. The A100 has no
save state, cheat engine or audio output yet, so F5 and `--cheat` do not
apply to it; `--cpu-rate` and `--timer-rate` are A-series only as well.

### The 6988 and 9188 dictionaries

Copy the complete [packed 6988 image](9x88.md#6988) and run
`bbk-emu --model 6988 --system-dir system --save-dir saves`.
Use Enter to open the calendar and Backspace to return to the desktop.

Use `--model 9188` to test [9188 OS startup](9x88.md#9188).
On either model, open a Longman entry and click 发音 on the device shell
to hear the word. The 6988 test uses “each” and the 9188 test uses “A”.

Run `bbk-emu --model 9688 --system-dir system` with the [standard V2.32 firmware](9x88.md#9688). The desktop opens without manual calibration.

### The 9288 family

Run `bbk-emu --model 9288 --system-dir system --save-dir saves`.
Use Enter to acknowledge the clock prompt and the arrow keys to navigate.
For the [9288T](9x88.md#9288t), use Page Up and Page Down for the blue
arrows, Backspace for 跳出 and F1 for power. Hold Shift on the keyboard
or click Shift on the panel before clicking the next key. With the packed V1.5
NAND, press Backspace to leave the calendar, then 3 for 听说
or 4 for 语法.
See [firmware setup](9x88.md) for image formats and the standard 9288T NAND image.

### The 9588 and 9388 dictionaries

Both dictionaries are the same JZ4740 (MIPS32) board with no card slot: the
firmware boots straight from a 528 MiB NAND image, which is both the firmware
and the storage. Start either without a `GAME` argument and select it with
`--model 9588` or `--model 9388`:

```bash
bbk-emu --system-dir /path/to/system --model 9588
bbk-emu --system-dir /path/to/system --model 9388
```

`nand.bin` in `system/bbkemu/9588/` or `system/bbkemu/9388/` is required. The
machine runs its own MIPS interpreter and SoC and draws a 240×320 RGB565 colour panel
inside a seven-key shell (Power, Ok, Cancel, four directions), with a measured
skin for each model. The 9388 boot-straps one GPIO differently so its stock
firmware starts. On the 9588, click or drag on the LCD to use the touch
panel. The 9388 touch panel is unavailable. Save states, cheats and the CPU/timer rate options do not
apply to either board yet; `--lcd-only` shows the bare 240×320 panel. Their
audio plays through the host audio device. The 9388 uses an external codec.

### The T800 and T900 point-reading pens

The T800 and T900 boot their linked RTOS kernel from
`system/bbkemu/T800/` or `system/bbkemu/T900/` with no card slot. Start them
without a `GAME` argument:

```bash
bbk-emu --system-dir /path/to/system --model T800
bbk-emu --system-dir /path/to/system --model T900 --save-dir saves
```

`sec0_kernel.bin`, `sec1_mplayer.bin` and `sec2_engine.bin` are required.
The book volumes `disk_a.img`, `disk_res.img`, `disk_hide.img`, `disk_3.img`
are optional. Settings live only in the save directory. Changed sectors and settings are written to
`<save>/bbkemu/<model>/` by default, leaving the original
files untouched. The window shows the device shell drawn over the product
photo, with the control-strip keys clickable: click the LCD for touch, the
two book pages for the point-reading pen, and the 开关 key for power. F1
controls power, Up/Down adjust volume, Backspace or M opens the menu
and Esc closes the emulator. Enter or Space confirms on T800 and repeats
on T900. B changes books and digits 1–8 select study functions. On T800,
Left/Right or Page Up/Down turn pages and P opens the pet. Drag on the LCD
to draw a stroke. For the T900 dictionary, press 面板, tap 英汉词典 on
the right page and use the printed keyboard.

Pass `--microphone` to allow recording during interactive sessions. The
default input device opens when the firmware requests recording and closes
after about half a second of emulated inactivity. Without the option or a
working device the firmware receives silence. Use `--save-dir` to persist
changed settings and pet progress. Keep each disk overlay and its matching
`.map` file together when moving saves.

Captured codec
audio plays through the default output device with 120 ms of buffering at
the start of each clip. Use a release build for smooth playback. See
[firmware setup](9x88.md#t800--t900) for timing and limitations.

### Dictionary mode

The `GAME` argument is optional. Leave it out and the emulator boots the
stock firmware on its own — no game card is inserted, so the machine comes up
as the electronic dictionary it is:

```bash
# 4988 as a dictionary
bbk-emu --system-dir /path/to/system --model 4988
```

The firmware's flash chip (2 MiB: system header, dictionary data, save area)
is kept in the model save directory as `flash.bin` and written back when the window
closes. The first launch starts from a factory-blank chip and the firmware
formats it, which is also why it asks `要清内存吗?` — answer with the `N` (否)
key and the dictionary menu appears. Every later launch reuses `flash.bin`
and skips the formatting.

Without a game, `F5`/`F8` save states to `state.sav` in the same folder
instead of next to a `.gam` file.

You can always print the built-in help with:

```bash
bbk-emu --help
```

## Synopsis

```text
bbk-emu [OPTIONS] [GAME_PATH]
```

## Options

| Option | Value | Default | Description |
|---|---|---|---|
| `<GAME_PATH>` | path | — | Path to the game file (`.gam`). Omit it to boot the firmware as a dictionary. |
| `--system-dir <DIR>` | path | `system` | Root directory of the firmware tree (`<DIR>/bbkemu/<model>/`). |
| `-s, --scale <N>` | `1`–`16` | `4` | Integer scaling factor for the window, screenshots and `--lcd-only` output. |
| `-f, --fullscreen` | flag | off | Run in a borderless window sized to the detected desktop resolution (800×600 if unavailable). |
| `-m, --model <MODEL>` | `4980`, `4988`, `5980`, `6988`, `7980`, `9188`, `9288`, `9288S`, `9288T`, `9688`, `9588`, `9388`, `A100`, `T800`, `T900` | `4980` | Select a firmware folder. The [preview-only models](#preview-only-models) are also accepted. |
| `-d, --debug` | flag | off | Enable debug logging output. |
| `-o, --output <PATH>` | path | `output.png` | Output file path for headless mode screenshots. |
| `--frames <N>` | integer | — | Run headless for N frames, save the whole device (or the screen with `--lcd-only`) to `--output`, then exit. |
| `--save-dir <DIR>` | directory | sibling `saves` | Store device flash, states, NAND changes and point-reader settings under `<DIR>/bbkemu/<model>/`. |
| `--microphone` | flag | off | Allow T800 and T900 recording through the default input device during interactive use. |
| `--lcd-only` | flag | off | Show only the screen at `--scale`: the LCD panel, or the “当前机型未实际支持” notice drawn as the screen for preview-only models. |
| `--shell-only` | flag | off | Show only the device shell with a blank screen; skips firmware and emulation. Mutually exclusive with `--lcd-only`. |
| `--cpu-rate <N>` | `0.25`–`8.0` | `1.0` | CPU clock rate multiplier. |
| `--timer-rate <N>` | `0.25`–`8.0` | `1.0` | Timer clock rate multiplier. |
| `--key-repeat-interval <N>` | integer (ms) | `0` | Minimum key repeat interval in milliseconds (0 = no limit). |
| `--cheat <CODE>` | string | — | Cheat code in format `AAAAAAVV` (address=value). Repeatable for multiple cheats. |
| `-S, --screenshot <PATH>` | path | — | Take a screenshot after N frames and exit (saves as PNG). |
| `--screenshot-frames <N>` | integer | `30` | Number of frames to run before taking screenshot. |

`--screenshot-frames` only has an effect together with `--screenshot`.

By default the emulator logs warnings, plus everything the frontend and the
emulation core print at info level. `--debug` raises those two to debug;
`RUST_LOG` overrides both, using the usual `env_logger` directives —
`RUST_LOG=off` is silent, `RUST_LOG=warn,bbkemu_core=debug` turns detail on for
the core alone. Targets are module paths, so the frontend's is `bbk_emu` (the
binary is `bbk-emu`), not the package name `bbkemu`.

## Default Key Mappings

| BBK Key | Physical Key | Action |
|---|---|---|
| 开关 (ON/OFF) | F1 | Power the device off and on |
| Up | ↑ Arrow | Navigate up |
| Down | ↓ Arrow | Navigate down |
| Left | ← Arrow | Navigate left |
| Right | → Arrow | Navigate right |
| Enter | Enter | Confirm / Select |
| Exit | Backspace | Back / Cancel |
| Del | Delete | Delete character |
| Space | Space | Space character |
| PgUp | Page Up | Previous page |
| PgDn | Page Down | Next page |
| 0-9 | 0-9 | Number input |
| A-Z | A-Z | Letter input |

## Hotkeys

| Key | Action |
|---|---|
| F1 | Power the device off / on (same as the 开关 key on the skin) |
| F5 | Save state (to `<game>.sav`) |
| F8 | Load state (from `<game>.sav`) |
| F12 | Take screenshot (saves as `bbkemu-screenshot.png`) |
| Escape | Exit emulator |

## Headless Mode

BBKEmu supports headless execution for automated testing and CI:

```bash
# Run for 100 frames and save screenshot
bbk-emu game.gam --frames 100 --output test.png

# Run with custom scale
bbk-emu game.gam --frames 50 --scale 2 --output screenshot.png
```

Headless mode is useful for:
- Automated game compatibility testing
- CI/CD pipelines
- Batch screenshot generation
- Regression testing

## Screenshot Mode

Take a screenshot after running a specific number of frames:

```bash
# Take screenshot after 30 frames (default)
bbk-emu game.gam --screenshot screenshot.png

# Take screenshot after 60 frames
bbk-emu game.gam --screenshot screenshot.png --screenshot-frames 60
```

## Device Display

By default the standalone frontend shows the whole A4980 device: a shell drawn
from raster primitives and embedded glyph data (no image assets), with the live
LCD composited into the screen. Clicking the on-screen keys sends the same BBK
key events as the keyboard, and the pressed key is highlighted.

Resizing or maximising the window re-renders the shell in a background thread
at the window's physical pixel size, resampled from the shell's source drawing
or reference photo. The previous shell stays usable until the replacement is
ready, so a maximised window keeps the detail of the original artwork instead
of an upscaled 600-pixel bitmap.

Use `--lcd-only` to show the screen alone at the selected scale:

```bash
bbk-emu game.gam --lcd-only
```

`--frames`, `--screenshot` and F12 save what the window shows: the whole device
with its screen by default, or only the screen with `--lcd-only`, always at
`--scale`. Use `--shell-only` for a blank-glass shell without firmware or
emulation.

## Clock Rate Adjustment

Fine-tune emulation speed for specific games:

```bash
# Run CPU at 2x speed
bbk-emu game.gam --cpu-rate 2.0

# Run timers at half speed
bbk-emu game.gam --timer-rate 0.5

# Combined adjustment
bbk-emu game.gam --cpu-rate 1.5 --timer-rate 0.75
```

## Cheat Codes

Apply cheat codes using the `AAAAAAVV` format (6-digit address + 2-digit value):

```bash
# Single cheat
bbk-emu game.gam --cheat "001234FF"

# Multiple cheats
bbk-emu game.gam --cheat "001234FF" --cheat "005678AB"
```

## Examples

```bash
# Basic usage
bbk-emu path/to/game.gam

# 2x scaling with specific model
bbk-emu --scale 2 --model 4988 --system-dir /path/to/system path/to/game.gam

# Fullscreen
bbk-emu --fullscreen game.gam

# Headless testing
bbk-emu game.gam --frames 200 --output test.png --debug

# Screenshot after 60 frames
bbk-emu game.gam --screenshot screenshot.png --screenshot-frames 60
```
