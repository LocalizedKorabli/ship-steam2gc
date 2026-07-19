use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::i18n::Language;

const APP_ID: &str = "org.localizedkorabli.ship-steam2gc";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StoredGame {
    Mk,
    Wows,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledClient {
    pub game: StoredGame,
    pub path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub installed_clients: Vec<InstalledClient>,
    #[serde(skip)]
    pub initialized: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: Language::default_for_system(),
            installed_clients: Vec::new(),
            initialized: false,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let Ok(path) = config_path() else {
            return Self::default();
        };
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        toml::from_str(&content)
            .map(|mut config: Self| {
                config.initialized = true;
                config
            })
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create config directory {}", parent.display())
            })?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(&path, content)
            .with_context(|| format!("failed to write config {}", path.display()))
    }

    pub fn save_language(language: Language) -> Result<()> {
        let mut config = Self::load();
        config.language = language;
        config.initialized = true;
        config.save()
    }

    pub fn record_installed_client(game: StoredGame, path: &std::path::Path) -> Result<()> {
        let mut config = Self::load();
        let normalized = normalize_path(path);
        let key = normalized.to_string_lossy().to_ascii_lowercase();
        if !config.installed_clients.iter().any(|existing| {
            existing.game == game && existing.path.to_string_lossy().to_ascii_lowercase() == key
        }) {
            config.installed_clients.push(InstalledClient {
                game,
                path: normalized,
            });
        }
        config.save()
    }
}

fn normalize_path(path: &std::path::Path) -> PathBuf {
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    canonical
}

pub fn config_path() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .context("LOCALAPPDATA environment variable is not available")?;
    Ok(PathBuf::from(local).join(APP_ID).join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_language_as_stable_config_value() {
        let content = toml::to_string(&Config {
            language: Language::Ru,
            installed_clients: vec![InstalledClient {
                game: StoredGame::Mk,
                path: PathBuf::from(r"D:\Games\Korabli"),
            }],
            initialized: true,
        })
        .unwrap();
        assert!(content.contains("language = \"ru\""));
        let parsed: Config = toml::from_str(&content).unwrap();
        assert_eq!(parsed.language, Language::Ru);
        assert_eq!(
            parsed.installed_clients,
            [InstalledClient {
                game: StoredGame::Mk,
                path: PathBuf::from(r"D:\Games\Korabli")
            }]
        );
        assert!(!parsed.initialized);
    }

    #[test]
    fn serializes_all_supported_language_codes() {
        let cases = [
            (Language::Zh, "zh"),
            (Language::ZhTw, "zh-tw"),
            (Language::En, "en"),
            (Language::Ru, "ru"),
            (Language::Ja, "ja"),
            (Language::De, "de"),
            (Language::Es, "es"),
        ];
        for (language, code) in cases {
            let content = toml::to_string(&Config {
                language,
                installed_clients: Vec::new(),
                initialized: true,
            })
            .unwrap();
            assert!(content.contains(&format!("language = \"{code}\"")));
        }
    }
}
