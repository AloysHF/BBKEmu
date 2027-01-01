//! GUI launcher used when `bbk-emu` is started without command-line arguments.
//!
//! Any argument (including `--help`, `--version`, a game path, or a headless
//! flag) keeps the existing CLI path untouched. Only the bare executable opens
//! the shared [`emu_shell`] window, which validates the firmware folder and
//! spawns this same executable with explicit CLI arguments.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use bbkemu_core::firmware::{self, layout};
use bbkemu_core::model;
use clap::CommandFactory;
use emu_shell::{
    ArgCategory, ArgSpec, FirmwareState, LaunchRequest, LauncherSpec, ModelOption, SystemDirMode,
};

const FIRMWARE_MODELS: &[&str] = &[
    "4980", "4988", "5980", "6988", "7980", "9188", "9288", "9288S", "9288T", "9388", "9588",
    "9688", "A100", "T800", "T900",
];

const SHELL_PREVIEW_MODELS: &[&str] = &[
    "3288", "3289", "3680", "3980", "3988", "4668", "4680", "5988", "6980",
];

/// Open the launcher window.
pub fn run() -> anyhow::Result<()> {
    let system_dir = default_system_dir();
    emu_shell::run(launcher_spec(system_dir)).map_err(anyhow::Error::msg)
}

/// Default firmware directory for the GUI: beside the executable first (the
/// Windows double-click case has an unrelated working directory), then the
/// CLI's relative `system` when it happens to exist.
fn default_system_dir() -> PathBuf {
    let exe_system = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("system")))
        .unwrap_or_else(|| PathBuf::from("system"));
    if exe_system.is_dir() {
        return exe_system;
    }
    let cwd_system = PathBuf::from("system");
    if cwd_system.is_dir() {
        return cwd_system;
    }
    exe_system
}

fn model_label(id: &str) -> String {
    let Some(bbk) = model::from_id(id) else {
        return id.to_string();
    };
    if bbk.name == bbk.id {
        bbk.id.to_string()
    } else {
        format!("{} ({})", bbk.name, bbk.id)
    }
}

fn launcher_spec(default_system_dir: PathBuf) -> LauncherSpec {
    let mut models = Vec::with_capacity(FIRMWARE_MODELS.len() + SHELL_PREVIEW_MODELS.len());
    for id in FIRMWARE_MODELS {
        models.push(ModelOption {
            id: (*id).to_string(),
            label: model_label(id),
            requires_firmware: true,
            note: "需要固件".to_string(),
        });
    }
    for id in SHELL_PREVIEW_MODELS {
        models.push(ModelOption {
            id: (*id).to_string(),
            label: model_label(id),
            requires_firmware: false,
            note: "外形预览，无需固件".to_string(),
        });
    }
    LauncherSpec {
        app_id: "bbkemu",
        window_title: "BBKEmu 启动器".to_string(),
        heading: "BBKEmu 启动器".to_string(),
        intro: "选择机型、固件目录和游戏文件后启动。命令行用法保持不变：bbk-emu --help。"
            .to_string(),
        models,
        default_model: Some("4980".to_string()),
        system_dir_mode: SystemDirMode::Required,
        default_system_dir,
        system_dir_label: "固件目录".to_string(),
        firmware_hint: "固件放在 <固件目录>/bbkemu/<机型>/ 下，例如 4980 需要 8.BIN 和 E.BIN；\
                        也可以把固件目录直接拖进窗口。"
            .to_string(),
        game_label: "游戏文件 (.gam)".to_string(),
        game_extensions: vec!["gam".to_string()],
        allow_launch_without_game: true,
        game_accepts_directory: false,
        args: cli_arg_specs(),
        firmware_check: firmware_state,
        build_args,
    }
}

struct ArgMeta {
    help: &'static str,
    value_hint: Option<&'static str>,
    category: ArgCategory,
}

fn arg_meta(long: &str) -> Option<ArgMeta> {
    let (help, value_hint, category) = match long {
        "scale" => (
            "显示缩放倍数（1–16）",
            Some("1–16"),
            ArgCategory::Interactive,
        ),
        "fullscreen" => ("全屏启动", None, ArgCategory::Interactive),
        "save-dir" => (
            "存档与设备数据目录（默认位于固件目录旁）",
            Some("目录"),
            ArgCategory::Interactive,
        ),
        "microphone" => (
            "允许 T800/T900 从默认麦克风录音",
            None,
            ArgCategory::Interactive,
        ),
        "debug" => ("输出调试日志", None, ArgCategory::Interactive),
        "swap-lcd" => ("交换 LCD 宽高（横屏显示）", None, ArgCategory::Interactive),
        "lcd-only" => (
            "只显示 LCD 区域，隐藏整机外壳",
            None,
            ArgCategory::Interactive,
        ),
        "cpu-rate" => (
            "CPU 时钟倍率（0.25–8.0）",
            Some("倍率"),
            ArgCategory::Interactive,
        ),
        "timer-rate" => (
            "定时器时钟倍率（0.25–8.0）",
            Some("倍率"),
            ArgCategory::Interactive,
        ),
        "key-repeat-interval" => (
            "按键连发最小间隔（毫秒，0 表示不限）",
            Some("毫秒"),
            ArgCategory::Interactive,
        ),
        "cheat" => (
            "金手指代码（AAAAAAVV，可重复）",
            Some("代码"),
            ArgCategory::Interactive,
        ),
        "import-book" => (
            "导入点读机 A 盘文件后退出",
            Some("文件"),
            ArgCategory::Batch,
        ),
        "list-books" => ("列出点读机根目录文件后退出", None, ArgCategory::Batch),
        "output" => (
            "无界面运行的截图输出路径",
            Some("PNG 路径"),
            ArgCategory::Batch,
        ),
        "frames" => ("无界面运行指定帧数后退出", Some("帧数"), ArgCategory::Batch),
        "screenshot" => (
            "运行 N 帧后截图并退出",
            Some("PNG 路径"),
            ArgCategory::Batch,
        ),
        "screenshot-frames" => ("截图前运行的帧数", Some("帧数"), ArgCategory::Batch),
        "model" => ("由顶部「机型」选择设置", Some("机型"), ArgCategory::Managed),
        "system-dir" => ("由顶部「固件目录」设置", Some("目录"), ArgCategory::Managed),
        _ => return None,
    };
    Some(ArgMeta {
        help,
        value_hint,
        category,
    })
}

/// Build the launcher's option list from the real CLI definition so the
/// picker, autocomplete and validation never drift from `bbk-emu --help`.
fn cli_arg_specs() -> Vec<ArgSpec> {
    let command = crate::Cli::command();
    let mut specs = Vec::new();
    for arg in command.get_arguments() {
        let id = arg.get_id().as_str();
        if arg.is_positional() || arg.is_hide_set() || matches!(id, "help" | "version") {
            continue;
        }
        let Some(long) = arg.get_long() else {
            continue;
        };
        let meta = arg_meta(long);
        let takes_value = arg.get_action().takes_values();
        let category = meta
            .as_ref()
            .map(|meta| meta.category)
            .unwrap_or(ArgCategory::Interactive);
        let value_name = if takes_value {
            Some(
                meta.as_ref()
                    .and_then(|meta| meta.value_hint)
                    .map(str::to_string)
                    .or_else(|| {
                        arg.get_value_names()
                            .and_then(|names| names.first())
                            .map(|name| name.to_string())
                    })
                    .unwrap_or_else(|| id.to_ascii_uppercase()),
            )
        } else {
            None
        };
        let choices = arg
            .get_possible_values()
            .into_iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| value.get_name().to_string())
            .collect();
        let default = arg
            .get_default_values()
            .first()
            .map(|value| value.to_string_lossy().into_owned())
            .filter(|value| !value.is_empty());
        let help = meta
            .as_ref()
            .map(|meta| meta.help.to_string())
            .or_else(|| arg.get_help().map(|help| help.to_string()))
            .unwrap_or_default();
        let multiple = matches!(
            arg.get_action(),
            clap::ArgAction::Append | clap::ArgAction::Count
        );
        specs.push(ArgSpec {
            long: long.to_string(),
            short: arg.get_short(),
            takes_value,
            value_name,
            choices,
            default,
            multiple,
            help,
            category,
        });
    }
    specs
}

fn firmware_state(model_id: &str, system_dir: &Path) -> FirmwareState {
    let Some(bbk) = model::from_id(model_id) else {
        return FirmwareState::Missing(format!("未知机型：{model_id}"));
    };
    if bbk.is_shell_only() {
        return FirmwareState::NotRequired;
    }
    let required: Vec<&str> = layout::files(bbk.id)
        .into_iter()
        .filter(|spec| spec.required)
        .map(|spec| spec.name)
        .collect();
    let expected_dir = system_dir.join(firmware::CORE_DIR).join(bbk.id);
    let Some(dir) = firmware::firmware_dir(system_dir, bbk) else {
        return FirmwareState::Missing(format!(
            "未找到目录 {}（需要 {}）。",
            expected_dir.display(),
            required.join("、")
        ));
    };
    let mut problems = Vec::new();
    for spec in layout::files(bbk.id)
        .into_iter()
        .filter(|spec| spec.required)
    {
        let path = dir.join(spec.name);
        match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => {
                if let Err(error) = layout::validate_size(bbk.id, spec.name, meta.len()) {
                    problems.push(error);
                }
            }
            _ => problems.push(format!("缺少 {}", spec.name)),
        }
    }
    if problems.is_empty() {
        FirmwareState::Ready
    } else {
        FirmwareState::Missing(format!(
            "目录 {} 不完整：{}。",
            dir.display(),
            problems.join("；")
        ))
    }
}

fn build_args(request: &LaunchRequest) -> Vec<OsString> {
    let mut args = Vec::new();
    if !request.firmware_only {
        if let Some(game) = &request.game_file {
            args.push(game.as_os_str().to_os_string());
        }
    }
    if let Some(model_id) = &request.model {
        args.push(OsString::from("--model"));
        args.push(OsString::from(model_id));
    }
    args.push(OsString::from("--system-dir"));
    args.push(request.system_dir.as_os_str().to_os_string());
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bbkemu-launcher-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn build_args_maps_request_to_existing_cli() {
        let request = LaunchRequest {
            model: Some("5988".into()),
            system_dir: PathBuf::from("D:/emu/system"),
            game_file: Some(PathBuf::from("D:/games/demo.gam")),
            firmware_only: false,
        };
        assert_eq!(
            build_args(&request),
            vec![
                OsString::from("D:/games/demo.gam"),
                OsString::from("--model"),
                OsString::from("5988"),
                OsString::from("--system-dir"),
                OsString::from("D:/emu/system"),
            ]
        );
    }

    #[test]
    fn firmware_only_ignores_selected_game() {
        let request = LaunchRequest {
            model: Some("4980".into()),
            system_dir: PathBuf::from("system"),
            game_file: Some(PathBuf::from("demo.gam")),
            firmware_only: true,
        };
        let args = build_args(&request);
        assert!(!args.iter().any(|arg| arg == "demo.gam"));
        assert_eq!(args[0], OsString::from("--model"));
    }

    #[test]
    fn shell_preview_needs_no_firmware() {
        assert_eq!(
            firmware_state("5988", Path::new("missing-system")),
            FirmwareState::NotRequired
        );
    }

    #[test]
    fn missing_firmware_directory_is_reported_with_expected_files() {
        let root = temp_dir("missing");
        let state = firmware_state("4980", &root);
        match state {
            FirmwareState::Missing(detail) => {
                assert!(detail.contains("bbkemu"), "{detail}");
                assert!(detail.contains("4980"), "{detail}");
                assert!(detail.contains("8.BIN"), "{detail}");
                assert!(detail.contains("E.BIN"), "{detail}");
            }
            other => panic!("expected missing firmware, got {other:?}"),
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn complete_firmware_directory_is_ready_and_wrong_size_is_rejected() {
        let root = temp_dir("ready");
        let dir = root.join("bbkemu").join("4988");
        fs::create_dir_all(&dir).unwrap();
        for spec in layout::files("4988")
            .into_iter()
            .filter(|spec| spec.required)
        {
            let path = dir.join(spec.name);
            let file = fs::File::create(&path).unwrap();
            file.set_len(spec.size.unwrap() as u64).unwrap();
        }
        assert_eq!(firmware_state("4988", &root), FirmwareState::Ready);

        fs::File::options()
            .write(true)
            .open(dir.join("E.BIN"))
            .unwrap()
            .set_len(123)
            .unwrap();
        match firmware_state("4988", &root) {
            FirmwareState::Missing(detail) => assert!(detail.contains("E.BIN"), "{detail}"),
            other => panic!("expected invalid firmware size, got {other:?}"),
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn arg_specs_cover_every_cli_option() {
        let specs = cli_arg_specs();
        let mut cli_longs: Vec<String> = crate::Cli::command()
            .get_arguments()
            .filter(|arg| !arg.is_positional() && !arg.is_hide_set())
            .filter_map(|arg| arg.get_long().map(str::to_string))
            .filter(|long| long != "help" && long != "version")
            .collect();
        cli_longs.sort();
        let mut spec_longs: Vec<String> = specs.iter().map(|spec| spec.long.clone()).collect();
        spec_longs.sort();
        assert_eq!(spec_longs, cli_longs);

        let fullscreen = specs
            .iter()
            .find(|spec| spec.long == "fullscreen")
            .expect("--fullscreen missing");
        assert_eq!(fullscreen.short, Some('f'));
        assert!(!fullscreen.takes_value);
        assert_eq!(fullscreen.category, ArgCategory::Interactive);
        assert!(fullscreen.help.contains("全屏"));

        let scale = specs
            .iter()
            .find(|spec| spec.long == "scale")
            .expect("--scale missing");
        assert_eq!(scale.short, Some('s'));
        assert!(scale.takes_value);
        assert_eq!(scale.value_name.as_deref(), Some("1–16"));
        assert_eq!(scale.default.as_deref(), Some("4"));

        let model = specs
            .iter()
            .find(|spec| spec.long == "model")
            .expect("--model missing");
        assert_eq!(model.category, ArgCategory::Managed);

        let system_dir = specs
            .iter()
            .find(|spec| spec.long == "system-dir")
            .expect("--system-dir missing");
        assert_eq!(system_dir.category, ArgCategory::Managed);

        let save_dir = specs
            .iter()
            .find(|spec| spec.long == "save-dir")
            .expect("--save-dir missing");
        assert_eq!(save_dir.category, ArgCategory::Interactive);
        assert!(save_dir.help.contains("存档"), "{}", save_dir.help);

        let cpu_rate = specs
            .iter()
            .find(|spec| spec.long == "cpu-rate")
            .expect("--cpu-rate missing");
        assert_eq!(cpu_rate.category, ArgCategory::Interactive);
        assert!(cpu_rate.help.contains("CPU"), "{}", cpu_rate.help);

        let cheat = specs
            .iter()
            .find(|spec| spec.long == "cheat")
            .expect("--cheat missing");
        assert!(cheat.multiple);

        let screenshot = specs
            .iter()
            .find(|spec| spec.long == "screenshot")
            .expect("--screenshot missing");
        assert_eq!(screenshot.short, Some('S'));
        assert_eq!(screenshot.category, ArgCategory::Batch);
    }

    #[test]
    fn launcher_lists_firmware_and_preview_models() {
        let spec = launcher_spec(PathBuf::from("system"));
        assert_eq!(spec.models.len(), 24);
        assert_eq!(spec.default_model.as_deref(), Some("4980"));
        let preview = spec
            .models
            .iter()
            .find(|model| model.id == "5988")
            .expect("preview model must be present");
        assert!(!preview.requires_firmware);
        let firmware = spec
            .models
            .iter()
            .find(|model| model.id == "A100")
            .expect("firmware model must be present");
        assert!(firmware.requires_firmware);
    }
}
