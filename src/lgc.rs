use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

pub fn find_lgc_api(explicit_dir: Option<&Path>) -> Result<PathBuf> {
    if let Some(dir) = explicit_dir {
        return validate(dir);
    }

    // Mirrors LKInstaller-Next's instance_detector.py: the lgc URL protocol
    // icon points at lgc.exe, whose parent is the Game Center directory.
    if let Ok(key) =
        RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Classes\lgc\DefaultIcon")
    {
        if let Ok(raw) = key.get_value::<String, _>("") {
            let executable = raw
                .split(',')
                .next()
                .unwrap_or(&raw)
                .trim()
                .trim_matches('"');
            if let Some(parent) = Path::new(executable).parent() {
                if let Ok(found) = validate(parent) {
                    return Ok(found);
                }
            }
        }
    }

    if let Some(program_data) = std::env::var_os("ProgramData") {
        let fallback = PathBuf::from(program_data).join(r"Lesta\GameCenter");
        if let Ok(found) = validate(&fallback) {
            return Ok(found);
        }
    }

    bail!("无法定位 Lesta Game Center。请确认已安装 LGC，或使用 --lgc-dir 指定包含 lgc.exe 的目录")
}

fn validate(dir: &Path) -> Result<PathBuf> {
    let api = dir.join(r"api\lgc_api.exe");
    if !api.is_file() {
        bail!("{} 中找不到 api\\lgc_api.exe", dir.display());
    }
    std::fs::canonicalize(&api).with_context(|| format!("无法读取 {}", api.display()))
}
