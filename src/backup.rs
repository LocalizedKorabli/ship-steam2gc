use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};

pub struct Backup {
    root: PathBuf,
    files: Vec<PathBuf>,
}

impl Backup {
    pub fn create(game_dir: &Path, relative_paths: &[PathBuf]) -> Result<Self> {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let root = game_dir
            .join(".steam2lgc-backup")
            .join(timestamp.to_string());
        fs::create_dir_all(&root).context("无法创建备份目录")?;

        let mut files = Vec::new();
        for relative in relative_paths {
            let source = game_dir.join(relative);
            if !source.is_file() {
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
