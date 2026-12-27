# BBKEmu — BBK Electronic Dictionary Game Emulator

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

BBKEmu is a Rust emulator for BBK (步步高) electronic dictionary games and firmware. It plays `.gam` cards on the A4980, A4988 and 5980 and boots the firmware of the 7980 study machine, the A100 下载王, and the 6988, 9188, 9288/9288S/9288T, 9688, 9588 and 9388 dictionaries. It runs on the desktop, in RetroArch, and in the browser via EmulatorJS.

## Features

- **Multi-core CPU emulation** — 6502/65C02 (mos6502), S1C33 and JZ4740 MIPS32 across the supported dictionary boards
- **Model-specific hardware** — bank-switched memory, model-specific LCD panels (monochrome, grayscale and 240×320 RGB565) and keyboard matrices
- **GAM cards and firmware boot** — A-series `.gam` cards plus NAND/NOR firmware boot on the other models
- **Device display** — code-drawn A4980 shell with live LCD and clickable keys (`--lcd-only` shows the LCD alone)
- **Audio and save states** — tone generation plus serialization-based save/load
- **Developer tools** — debugger with breakpoints, watchpoints and syscall logging, plus a ROM analyzer
- **Three frontends** — standalone window, libretro core for RetroArch, and WebAssembly core for browser play
- **Headless diagnostics** — frame-limited runs and PNG screenshots without a window

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (stable) and the model's own firmware (not distributed; see [Loading Games](docs/Standalone-Emulator.md#loading-games)).

```bash
cargo build -p bbkemu --release
target/release/bbk-emu game.gam --system-dir /path/to/system --model 4980
```

- **Desktop**: [Standalone Emulator](docs/Standalone-Emulator.md) — full options, key mappings and supported models
- **RetroArch**: [RetroArch Core](docs/RetroArch-Core.md) — installation, core options and RetroPad mapping
- **Browser**: [EmulatorJS Core](docs/EmulatorJS-Core.md) — online player and self-hosting

## Documentation

- [Standalone Emulator](docs/Standalone-Emulator.md) — installation, firmware layout, CLI options and controls
- [RetroArch Core](docs/RetroArch-Core.md) — installation, supported features and core options
- [Mobile & Console Cores](docs/Android-Libretro-Core.md) — [Android](docs/Android-Libretro-Core.md), [iOS](docs/iOS-Libretro-Core.md), [EmulatorJS](docs/EmulatorJS-Core.md)
- [Dictionary Firmware](docs/9x88.md) — 6988, 9188, 9288 family, 9688, 9388/9588 setup and timing
- [Game File Formats](docs/Game-File-Formats.md) — `.gam` structure and execution flow
- [Game Compatibility](docs/GAME-COMPATIBILITY.md) — tested cards, firmware games and game resources
- [Contributing](docs/CONTRIBUTING.md) — project structure and PR process

## Acknowledgments

Some code is based on gam4980 and BBK-simulator, and this project relies heavily on mos6502 for accurate 6502 CPU emulation. Thanks to all related developers for their contributions.

- [gam4980](https://codeberg.org/iyzsong/gam4980)
- [BBK-simulator](https://gitee.com/BA4988/BBK-simulator)
- [mos6502](https://crates.io/crates/mos6502)

## License

This project is licensed under the [GNU General Public License v3.0 or later](LICENSE).
