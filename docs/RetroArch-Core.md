# RetroArch Core

BBKEmu is available as a libretro core for RetroArch on Windows, Linux,
macOS, Android, and iOS. This guide covers installation, loading content,
supported frontend features, controls, and core options.

## Installation

### Online Updater

1. Open RetroArch.
2. Go to **Main Menu > Online Updater > Core Downloader**.
3. Select **BBKEmu**.

### Manual Installation

Download the core from the
[Releases](https://github.com/AloysHF/BBKEmu/releases) page. Copy
`bbkemu_libretro.dll` (`.so` on Linux or `.dylib` on macOS) to
RetroArch's `cores/` directory, and copy `bbkemu_libretro.info` to its
`info/` directory.

## Loading Games

1. Open RetroArch and select **Load Core > BBKEmu**.
2. Select **Load Content**.
3. Choose a `.gam` file, or start the 7980 / 9588 / 9388 without content (or
   with their NAND dump) after selecting that model.

ROM files (`8.BIN` and `E.BIN`) should be placed in RetroArch's
`system/bbkemu/<model>/` directory (`system/bbkemu/4980/`,
`system/bbkemu/4988/`, `system/bbkemu/7980/` for the study machine, or
`system/bbkemu/9588/` / `system/bbkemu/9388/` for the dictionaries, which hold
`nand.bin`). Select the matching model in **Quick Menu > Core Options > BBK
Model**. File names are case-sensitive.

For the 5980, put `4.BIN` (16 MiB), `8.BIN` and `E.BIN` (2 MiB each)
in `system/bbkemu/5980/`. Select **5980** before loading content.
Start the core without content for [dictionary mode](Standalone-Emulator.md#the-5980-dictionary)
or load a `.gam` file. Reload the core after changing the model.

## Controls

Every model can be started without content: the core advertises
`RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME`, so **Load Core > BBKEmu** boots the
selected model's firmware directly (useful for the dictionary and newer
systems, and required by the A100).

In the default **Device Shell (Full Keyboard)** view, mouse or touch-pointer
clicks on the drawn device buttons work like pressing the physical keys,
including the bottom keyboard. The core option `bbkemu_device_shell = disabled`
switches to LCD-only view; on touch models, pointer clicks then map to LCD
touch coordinates instead of shell buttons.

## Mobile Platforms

The same libretro core architecture is available on mobile platforms, with
platform-specific installation requirements:

- [Android Libretro Core](Android-Libretro-Core.md)
- [iOS Libretro Core](iOS-Libretro-Core.md)

## Console Platforms

- [Switch Libretro Core](Switch-Libretro-Core.md)
- [PS Vita Libretro Core](PSV-Libretro-Core.md)

## Supported Features

- ✅ Video output (RGB565 pixel format)
- ✅ Audio output (7980 PSG, S1C33 WAV, 9188 PCM, JZ4740 AIC, T800/T900 PCM)
- ✅ RetroPad input handling
- ✅ `.gam` content loading
- ✅ Save states
- ✅ Live core options
- ✅ SRAM support (flash memory)
- ✅ Cheat codes support

## RetroPad Button Mapping

| RetroPad Button | BBK Key | Action |
|---|---|---|
| D-Pad Left | Left | Navigate left |
| D-Pad Right | Right | Navigate right |
| D-Pad Up | Up | Navigate up |
| D-Pad Down | Down | Navigate down |
| A | Enter | Confirm |
| B | Exit | Back / Cancel |
| L3 | — | Toggle device shell / LCD view |

The `F1` key on a RetroArch keyboard (if keyboard input is enabled) is the
device's 开关 key: it powers the machine off, and pressing it again powers it
back on where it left off.

## Core Options

Options are available from **Quick Menu > Core Options**. Model selection
applies on content load.

| Option | Values | Default | Effect |
|---|---|---|---|
| Point-reading Microphone | disabled, enabled | disabled | Allow T800 and T900 capture on frontends providing the libretro microphone interface v1. |
| BBK Model | 4980, 4988, 5980, 6988, 7980, 9188, 9288, 9288S, 9288T, 9688, 9588, 9388, A100, T800, T900 | 4980 | Machine to emulate; selects the `bbkemu/<model>/` firmware folder |
| Device Shell (Full Keyboard) | enabled, disabled | enabled | Show the full device shell with its on-screen keys or only the bare LCD (L3 toggles live) |
| Swap LCD Width/Height | portrait, landscape | portrait | Swap display dimensions for landscape orientation |
| CPU Clock Rate | 0.25, 0.50, 0.75, 1.00, 1.50, 2.00, 3.00, 4.00, 8.00 | 1.00 | CPU speed multiplier |
| Timer Clock Rate | 0.25, 0.50, 0.75, 1.00, 1.50, 2.00, 3.00, 4.00, 8.00 | 1.00 | Timer speed multiplier |
| Key Repeat Interval | 0, 50, 100, 150, 200, 250, 300, 400, 500 | 0 | Minimum interval between repeated key presses (ms); 0 = no limit |

### BBK Model

Selects the machine and, with it, the firmware folder. The A-series models load
`8.BIN` and `E.BIN` and run a `.gam` card. The 7980 loads `syscode.bin` from
`system/bbkemu/7980/`, boots its own firmware, and takes the content file as a
NAND image when one is supplied — start it without content, or with a NAND
dump, rather than with a `.gam`. The A100 loads `A100.ROM`, `FLASH.ROM` and
`RAM.ROM` from `system/bbkemu/A100/` and starts without content (a content
file is refused, since it has no card slot). Its flash changes are saved to
`bbkemu_A100.flash` in the frontend save directory and restored on the next
load.

The 7980, 9188, S1C33 dictionaries and 9388/9588/9688 send the same
44.1 kHz mono signal to both channels. T800 and T900 preserve stereo when
available. The core uses the batch callback when available and otherwise sends
individual stereo pairs. On 6988, 9188 and 9288, open a dictionary entry and
click 发音 on the shell. For 9288S use the on-screen speaker. The 9288T needs
[recovery files](9x88.md#9288t). See [A-series speech](9x88.md#a-series-speech)
for the optional PCM bank. A100 audio is unavailable. Save states,
cheats and the CPU/timer rate options apply to the A-series only.

For the 6988, copy the entire [CD system directory](9x88.md#6988) to
`system/bbkemu/6988/系统/`, select 6988 and start without content.
Modified NAND blocks go to the frontend save directory when available.
If your frontend forwards keyboard events, use Enter for confirmation,
Escape for Exit and the arrow keys for navigation. Type letters or numbers
directly into the dictionary. Backspace and Delete erase a character.

Select 9688 and start without content after installing the [JZ4740 recovery package](9x88.md#9688). The V2.32 package opens the desktop automatically. Use the pointer to tap the LCD.

Start the 9188 without content. Put `9188_OS2.abs` and `系统恢复目录/` in `system/bbkemu/9188/`.

The 9288 family boots from `system/bbkemu/<model>/nand.bin` without content or accepts a
raw NAND as content. Modified blocks go to the frontend save directory when
available. Use the pointer on the 9288S LCD for calibration. On the
[9288T](9x88.md#9288t), a forwarded Shift key modifies the current key
while held. Page Up and Page Down send the blue arrow keys. To use the
optional V1.5 recovery tree, select 9288T and start without content.
Opening a NAND file directly uses that image alone.

Select T800 or T900 and start without content after copying the linked
firmware files to `system/bbkemu/T800/` or `system/bbkemu/T900/`
(see [firmware setup](9x88.md#t800--t900)). Changed book volumes and
settings and pet progress go to the frontend save directory when available.
Keep the `.overlay` and `.overlay.map` files together. The optional microphone
opens on a recording request. A disabled or unavailable microphone supplies
silence. Hold and move the pointer on the LCD to draw. With the full
device shell shown, the pointer taps the touch panel on the LCD and the
point-reading pen on the two book pages. RetroPad directions, A and B drive
the main keys and the remaining buttons the study keys; the keyboard's
letters, digits and navigation keys map to the same keys. Captured codec
audio is buffered for 20 ms at the start of each clip, resampled to
44.1 kHz stereo and sent through the libretro audio callback.

The 9588 and 9388 select `system/bbkemu/9588/nand.bin` or
`system/bbkemu/9388/nand.bin` and boot that image on their respective MIPS boards;
they start without content as well as with a supplied NAND dump. They likewise
have no save states, cheats or CPU/timer rate options; their AIC audio plays
through the same stream.

Which 7980 titles exist is decided by the NAND image. A stock chip carries the
built-in programs but not the dictionaries, so the dictionary entries answer
`open file error` and the 背诵 category answers 您需要下载字典数据 — the firmware's
own response to a chip without downloaded dictionary data, not an emulation
fault.

### Swap LCD Width/Height

Some BBK games are designed for landscape display. This option swaps the LCD
dimensions (159×96 becomes 96×159) for better gameplay on widescreen displays.

### CPU Clock Rate

Adjusts the CPU emulation speed. Useful for games that run too fast or too slow
on default settings. Lower values slow down the CPU, higher values speed it up.

### Timer Clock Rate

Adjusts the timer interrupt frequency independently from the CPU. Some games
use timers for animation timing, music tempo, or input repeat behavior.

### Key Repeat Interval

Sets the minimum time (in milliseconds) between repeated key presses when a
button is held down. This prevents overly rapid input in games that are
sensitive to key repeat speed.

- **0** — No limit (fastest repeat, default behavior)
- **50–500** — Increasingly slower repeat rates

## Cheats

BBKEmu supports cheat codes through RetroArch's cheat interface. Use the
`AAAAAAVV` format (6-digit address + 2-digit value).

1. Load a game and open **Quick Menu > Cheats**.
2. Select **Add New Code to Top** or **Add New Code to Bottom**.
3. Enter the cheat code (e.g., `001234FF`).
4. Set **Enabled** to **On**.
5. Return to the Cheats menu and select **Apply Changes**.

See the official
[RetroArch cheat code guide](https://docs.libretro.com/guides/cheat-codes/)
for more information.
