use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

pub fn find_lgc_api(explicit_dir: Option<&Path>) -> Result<PathBuf> {
    find_game_center_api(
        explicit_dir,
        r"Software\Classes\lgc\DefaultIcon",
        r"Lesta\GameCenter",
        r"api\lgc_api.exe",
        "Lesta Game Center",
        "LGC",
    )
}

pub fn find_wgc_api(explicit_dir: Option<&Path>) -> Result<PathBuf> {
    find_game_center_api(
        explicit_dir,
        r"Software\Classes\wgc\DefaultIcon",
        r"Wargaming.net\GameCenter",
        r"api\wgc_api.exe",
        "Wargaming.net Game Center",
        "WGC",
    )
}

fn find_game_center_api(
    explicit_dir: Option<&Path>,
    protocol_key: &str,
    fallback_relative: &str,
    api_relative: &str,
    display_name: &str,
    short_name: &str,
) -> Result<PathBuf> {
    if let Some(dir) = explicit_dir {
        return validate(dir, api_relative);
    }

    // Mirrors LKInstaller-Next's instance_detector.py: the lgc URL protocol
    // icon points at lgc.exe, whose parent is the Game Center directory.
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(protocol_key) {
        if let Ok(raw) = key.get_value::<String, _>("") {
            let executable = raw
                .split(',')
                .next()
                .unwrap_or(&raw)
                .trim()
                .trim_matches('"');
            if let Some(parent) = Path::new(executable).parent() {
                if let Ok(found) = validate(parent, api_relative) {
                    return Ok(found);
                }
            }
        }
    }

    if let Some(program_data) = std::env::var_os("ProgramData") {
        let fallback = PathBuf::from(program_data).join(fallback_relative);
        if let Ok(found) = validate(&fallback, api_relative) {
            return Ok(found);
        }
    }

    bail!("无法定位 {display_name}。请确认已安装 {short_name}，或通过命令行指定其安装目录")
}

fn validate(dir: &Path, api_relative: &str) -> Result<PathBuf> {
    let api = dir.join(api_relative);
    if !api.is_file() {
        bail!("{} 中找不到 {}", dir.display(), api_relative);
    }
    std::fs::canonicalize(&api).with_context(|| format!("无法读取 {}", api.display()))
}
