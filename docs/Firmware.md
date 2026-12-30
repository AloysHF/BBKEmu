# Firmware migration

All frontends read exact names below `system/bbkemu/`. Keep the original files outside that directory. Use a fresh destination. The emulator no longer builds recovery trees at startup.

| Folder | Runtime files |
| --- | --- |
| 4980, 4988 | `8.BIN`, `E.BIN`, optional `4.BIN` and matching `A.BIN` + `C.BIN` |
| 5980 | `4.BIN`, `8.BIN`, `E.BIN` |
| shared | Optional A-series `speech.pcm` |
| 6988, 9288, 9288S, 9288T, 9388, 9588 | Each model's own `nand.bin` |
| 7980 | Rename `syscode.bin` to `nor.bin`. Optional `nand.bin` |
| 9188 | `kernel.bin`, `disk.img` |
| 9688 | `kernel.bin`, `nand.bin` |
| A100 | Copy original `A100.ROM`, `FLASH.ROM`, `RAM.ROM` as `rom.bin`, `flash.bin`, `ram.bin` |
| T800, T900 | `sec0_kernel.bin`, `sec1_mplayer.bin`, `sec2_engine.bin` and optional `disk_a.img`, `disk_res.img`, `disk_hide.img`, `disk_3.img` |

## Pack recovery files

Build from source with Cargo. The tool is excluded from release archives. Run the command for the model you own. Each command creates a new model directory and refuses to overwrite one. Source folders are described in the [dictionary guide](9x88.md).

```sh
cargo run --release -p bbkemu-rom-tool -- pack --model 6988 --input source/6988 --output system/bbkemu
cargo run --release -p bbkemu-rom-tool -- pack --model 9188 --input source/9188 --output system/bbkemu
cargo run --release -p bbkemu-rom-tool -- pack --model 9288T --input source/9288T --output system/bbkemu
cargo run --release -p bbkemu-rom-tool -- pack --model 9688 --input source/9688 --output system/bbkemu
```

Use the 6988 CD `系统/` directory, the 9188 `9188_OS2.abs` and `系统恢复目录/`, the 9288T programmer `nand.bin` alongside `系统恢复目录/`, or the 9688 `底层升级4740/C100.bin` and `系统数据/`, respectively. Keep these paths relative to the model input folder. A complete 9288T NAND can be used directly.

## Preserve saves

Close the emulator first. Standalone uses a sibling `saves` directory beside the system directory unless overridden by `--save-dir DIR`. Copy dictionary `flash.bin`, `state.sav`, existing NAND changes and point-reader `sysinfo.bin` and disk overlays (including maps) into `saves/bbkemu/<model>/`. Keep the original A100 template in firmware and copy the last writable `FLASH.ROM` to `saves/bbkemu/A100/flash.bin`. Keep backups and avoid overwriting newer saves. Without settings, calibrate the point reader on first boot. GAM states stay beside the game. Libretro uses the frontend save directory.

To inspect an image, run `cargo run --release -p bbkemu-rom-tool -- info system/bbkemu/6988/nand.bin`. The tool streams SHA-256 without a version database. Run `analyze system/bbkemu/4980/E.BIN --bank-d ea8 disasm D000` for OS analysis. Tests that enter calibrated point-reader applications read a 2048-byte settings fixture from the sibling save directory or `BBKEMU_SAVE_DIR` without attaching writable disks.

The 9288T clock warning, second dictionary and Shift/power tests exercise the bare programmer image with its missing-application dialog. Set `BBKEMU_9288T_PROGRAMMER` to that original file. Application and pronunciation tests use the packed NAND under `BBKEMU_SYSTEM_DIR`.

## Check installed files

Run `cargo run --release -p bbkemu-rom-tool -- check --system-dir system` to check all installed models. Add `--model 9188` to require one folder. Checks include case-sensitive filenames, required files, size, selected headers, boot pages and the point-reader kernel CRC. Extra files produce warnings. A successful check does not establish firmware provenance or guarantee application compatibility.
