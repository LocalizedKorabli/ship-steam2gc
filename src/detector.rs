use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

const MK_STEAM_APP_ID: &str = "3114940";
const WOWS_STEAM_APP_ID: &str = "552990";

pub fn detect_mk_steam_instances() -> Vec<PathBuf> {
    detect_steam_app(MK_STEAM_APP_ID, is_mk_steam_instance)
}

pub fn detect_wows_steam_instances() -> Vec<PathBuf> {
    detect_steam_app(WOWS_STEAM_APP_ID, is_wows_steam_instance)
}

fn detect_steam_app(app_id: &str, validate: fn(&Path) -> bool) -> Vec<PathBuf> {
    let Some(steam_dir) = steam_install_dir() else {
        return Vec::new();
    };

    let mut steamapps = vec![steam_dir.join("steamapps")];
    let library_file = steam_dir.join(r"steamapps\libraryfolders.vdf");
    if let Ok(content) = fs::read_to_string(library_file) {
        for path in vdf_values(&content, "path") {
            steamapps.push(PathBuf::from(path).join("steamapps"));
        }
    }

    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for library in steamapps {
        let manifest = library.join(format!("appmanifest_{app_id}.acf"));
        let Ok(content) = fs::read_to_string(manifest) else {
            continue;
        };
        let Some(install_dir) = vdf_values(&content, "installdir").into_iter().next() else {
            continue;
        };
        let game_dir = library.join("common").join(install_dir);
        if !validate(&game_dir) {
            continue;
        }
        let normalized = fs::canonicalize(&game_dir)
            .map(strip_verbatim_prefix)
            .unwrap_or(game_dir);
        let key = normalized.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            found.push(normalized);
        }
    }
    found
}

fn steam_install_dir() -> Option<PathBuf> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for key_path in [r"SOFTWARE\Wow6432Node\Valve\Steam", r"SOFTWARE\Valve\Steam"] {
        let Ok(key) = hklm.open_subkey(key_path) else {
            continue;
        };
        if let Ok(path) = key.get_value::<String, _>("InstallPath") {
            return Some(PathBuf::from(path));
        }
    }
    None
}

fn is_mk_steam_instance(path: &Path) -> bool {
    path.is_dir()
        && path.join("Korabli.exe").is_file()
        && path.join("bin").is_dir()
        && path.join("steam_api64.dll").is_file()
}

fn is_wows_steam_instance(path: &Path) -> bool {
    path.is_dir()
        && path.join("WorldOfWarships.exe").is_file()
        && path.join("bin").is_dir()
        && path.join("steam_api64.dll").is_file()
}

fn vdf_values(content: &str, wanted_key: &str) -> Vec<String> {
    content
        .lines()
        .flat_map(|line| {
            let tokens = quoted_tokens(line);
            tokens
                .windows(2)
                .filter(|pair| pair[0].eq_ignore_ascii_case(wanted_key))
                .map(|pair| pair[1].clone())
                .collect::<Vec<_>>()
        })
        .collect()
}

fn quoted_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut escaped = false;

    for character in line.chars() {
        if !quoted {
            if character == '"' {
                quoted = true;
                current.clear();
            }
            continue;
        }
        if escaped {
            if !matches!(character, '\\' | '"') {
                current.push('\\');
            }
            current.push(character);
            escaped = false;
        } else {
            match character {
                '\\' => escaped = true,
                '"' => {
                    quoted = false;
                    tokens.push(current.clone());
                }
                _ => current.push(character),
            }
        }
    }
    if escaped {
        current.push('\\');
    }
    tokens
}

fn strip_verbatim_prefix(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_paths_and_install_dir_from_vdf() {
        let libraries = r#"
            "libraryfolders"
            {
                "0" { "path" "C:\\Program Files (x86)\\Steam" }
                "1"
                {
                    "path" "D:\\SteamLibrary"
                }
            }
        "#;
        assert_eq!(
            vdf_values(libraries, "path"),
            [
                r"C:\Program Files (x86)\Steam".to_owned(),
                r"D:\SteamLibrary".to_owned()
            ]
        );

        let manifest = r#""AppState" { "installdir" "Korabli" }"#;
        assert_eq!(vdf_values(manifest, "installdir"), ["Korabli"]);

        let single_slashes = r#""path" "D:\SteamLibrary""#;
        assert_eq!(vdf_values(single_slashes, "path"), [r"D:\SteamLibrary"]);
    }

    #[test]
    fn converts_verbatim_paths_to_normal_windows_paths() {
        assert_eq!(
            strip_verbatim_prefix(PathBuf::from(r"\\?\D:\SteamLibrary\Korabli")),
            PathBuf::from(r"D:\SteamLibrary\Korabli")
        );
        assert_eq!(
            strip_verbatim_prefix(PathBuf::from(r"\\?\UNC\server\share\Korabli")),
            PathBuf::from(r"\\server\share\Korabli")
        );
    }
}
