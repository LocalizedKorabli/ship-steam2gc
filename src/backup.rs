use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

const BACKUP_DIR: &str = ".steam2lgc-backup";
const MANIFEST_FILE: &str = "manifest.toml";

#[derive(Debug, Serialize, Deserialize)]
struct BackupManifest {
    format_version: u32,
    replaced_files: Vec<String>,
    created_files: Vec<String>,
}

pub struct RestoreReport {
    pub restored_files: usize,
    pub removed_files: usize,
    pub legacy: bool,
}

pub struct Backup {
    root: PathBuf,
    files: Vec<PathBuf>,
}

impl Backup {
    pub fn create(game_dir: &Path, relative_paths: &[PathBuf]) -> Result<Self> {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let root = game_dir.join(BACKUP_DIR).join(timestamp.to_string());
        fs::create_dir_all(&root).context("无法创建备份目录")?;

        let mut files = Vec::new();
        let mut created = Vec::new();
        for relative in relative_paths {
            let source = game_dir.join(relative);
            if !source.is_file() {
                created.push(path_string(relative));
                continue;
            }
            let destination = root.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&source, &destination).with_context(|| {
                format!("无法备份 {} 到 {}", source.display(), destination.display())
            })?;
            files.push(relative.clone());
        }
        let manifest = BackupManifest {
            format_version: 1,
            replaced_files: files.iter().map(|path| path_string(path)).collect(),
            created_files: created,
        };
        fs::write(root.join(MANIFEST_FILE), toml::to_string_pretty(&manifest)?)
            .context("无法写入备份 manifest")?;
        Ok(Self { root, files })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    fn restore(&self, game_dir: &Path) {
        for relative in &self.files {
            let source = self.root.join(relative);
            let destination = game_dir.join(relative);
            if let Some(parent) = destination.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(source, destination);
        }
    }
}

pub fn list_backups(game_dir: &Path) -> Vec<PathBuf> {
    let root = game_dir.join(BACKUP_DIR);
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut backups: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    backups.sort_by(|left, right| right.file_name().cmp(&left.file_name()));
    backups
}

pub fn restore_backup(game_dir: &Path, backup_dir: &Path) -> Result<RestoreReport> {
    validate_backup_location(game_dir, backup_dir)?;
    let manifest_path = backup_dir.join(MANIFEST_FILE);
    if !manifest_path.is_file() {
        let restored = restore_legacy_directory(game_dir, backup_dir)?;
        return Ok(RestoreReport {
            restored_files: restored,
            removed_files: 0,
            legacy: true,
        });
    }

    let content = fs::read_to_string(&manifest_path).context("无法读取备份 manifest")?;
    let manifest: BackupManifest = toml::from_str(&content).context("无法解析备份 manifest")?;
    if manifest.format_version != 1 {
        bail!("不支持的备份格式版本: {}", manifest.format_version);
    }

    let mut restored = 0;
    for relative in &manifest.replaced_files {
        let relative = safe_relative(relative)?;
        let source = backup_dir.join(&relative);
        if !source.is_file() {
            bail!("备份文件缺失: {}", source.display());
        }
        let destination = game_dir.join(&relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&source, &destination).with_context(|| {
            format!("无法从 {} 还原 {}", source.display(), destination.display())
        })?;
        restored += 1;
    }

    let mut removed = 0;
    for relative in &manifest.created_files {
        let destination = game_dir.join(safe_relative(relative)?);
        if destination.is_file() {
            fs::remove_file(&destination)
                .with_context(|| format!("无法删除 {}", destination.display()))?;
            removed += 1;
        }
    }
    Ok(RestoreReport {
        restored_files: restored,
        removed_files: removed,
        legacy: false,
    })
}

fn validate_backup_location(game_dir: &Path, backup_dir: &Path) -> Result<()> {
    let expected_root =
        fs::canonicalize(game_dir.join(BACKUP_DIR)).context("游戏目录中没有备份根目录")?;
    let actual = fs::canonicalize(backup_dir).context("备份目录不存在")?;
    if actual.parent() != Some(expected_root.as_path()) {
        bail!("所选目录不是该游戏实例的直接备份");
    }
    Ok(())
}

fn restore_legacy_directory(game_dir: &Path, backup_dir: &Path) -> Result<usize> {
    fn visit(game_dir: &Path, backup_dir: &Path, current: &Path, count: &mut usize) -> Result<()> {
        for entry in fs::read_dir(current)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                visit(game_dir, backup_dir, &path, count)?;
            } else if path.file_name().and_then(|name| name.to_str()) != Some(MANIFEST_FILE) {
                let relative = path.strip_prefix(backup_dir)?;
                let destination = game_dir.join(relative);
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&path, &destination)?;
                *count += 1;
            }
        }
        Ok(())
    }

    let mut count = 0;
    visit(game_dir, backup_dir, backup_dir, &mut count)?;
    Ok(count)
}

fn safe_relative(value: &str) -> Result<PathBuf> {
    let path = PathBuf::from(value);
    if path.is_absolute()
        || path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        bail!("备份 manifest 包含不安全路径: {value}");
    }
    Ok(path)
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn apply_staged_files(
    staging: &Path,
    game_dir: &Path,
    relative_paths: &[PathBuf],
    backup: &Backup,
) -> Result<()> {
    let mut created = Vec::new();
    for relative in relative_paths {
        let source = staging.join(relative);
        if !source.is_file() {
            backup.restore(game_dir);
            bail!("暂存文件缺失: {}", source.display());
        }
        let destination = game_dir.join(relative);
        let existed = destination.exists();
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        if let Err(error) = fs::copy(&source, &destination) {
            backup.restore(game_dir);
            for path in created {
                let _ = fs::remove_file(path);
            }
            return Err(error).with_context(|| format!("无法覆盖 {}", destination.display()));
        }
        if !existed {
            created.push(destination);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_replaced_and_removes_created_files() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join("replaced.dll"), b"steam").unwrap();

        let paths = vec![PathBuf::from("replaced.dll"), PathBuf::from("created.dll")];
        let backup = Backup::create(&game, &paths).unwrap();
        fs::write(game.join("replaced.dll"), b"lgc").unwrap();
        fs::write(game.join("created.dll"), b"lgc").unwrap();

        let report = restore_backup(&game, backup.root()).unwrap();
        assert_eq!(report.restored_files, 1);
        assert_eq!(report.removed_files, 1);
        assert!(!report.legacy);
        assert_eq!(fs::read(game.join("replaced.dll")).unwrap(), b"steam");
        assert!(!game.join("created.dll").exists());
    }

    #[test]
    fn restores_legacy_backup_without_deleting_files() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("game");
        let legacy = game.join(BACKUP_DIR).join("123");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("original.dll"), b"steam").unwrap();
        fs::write(game.join("added.dll"), b"lgc").unwrap();

        let report = restore_backup(&game, &legacy).unwrap();
        assert!(report.legacy);
        assert_eq!(report.restored_files, 1);
        assert!(game.join("added.dll").exists());
    }
}
