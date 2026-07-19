use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use gc_download::types::ArchiveEntry;

#[derive(Debug, Clone)]
pub struct PlannedArchiveFile {
    pub archive_name: String,
    pub destination: PathBuf,
}

#[derive(Debug)]
pub struct Selection {
    pub files: Vec<PlannedArchiveFile>,
    pub available_builds: Vec<String>,
    pub matched_builds: Vec<String>,
}

pub fn select_archive_files(
    entries: &[ArchiveEntry],
    game_dir: &Path,
    api_dll: &str,
) -> Result<Selection> {
    let mut root_files = Vec::new();
    let mut build_files = Vec::new();
    let mut available_builds = BTreeSet::new();

    for entry in entries {
        let normalized = entry.filename.replace('\\', "/");
        match normalized.as_str() {
            value if matches_core_file(value, api_dll) => {
                root_files.push(to_plan(entry, &normalized))
            }
            _ => {
                let components: Vec<_> = normalized.split('/').collect();
                if components.len() == 4
                    && components[0] == "bin"
                    && components[2] == "bin64"
                    && matches_core_file(components[3], api_dll)
                {
                    available_builds.insert(components[1].to_owned());
                    build_files.push((components[1].to_owned(), to_plan(entry, &normalized)));
                }
            }
        }
    }

    if root_files.len() != 2 {
        bail!(
            "locale 归档应包含根目录 {api_dll} 和 platform64.dll，实际找到 {} 个",
            root_files.len()
        );
    }

    let matched: BTreeSet<String> = available_builds
        .iter()
        .filter(|build| game_dir.join("bin").join(build).is_dir())
        .cloned()
        .collect();

    let mut files = root_files;
    files.extend(
        build_files
            .into_iter()
            .filter(|(build, _)| matched.contains(build))
            .map(|(_, file)| file),
    );

    for build in &matched {
        let count = files
            .iter()
            .filter(|file| file.destination.starts_with(Path::new("bin").join(build)))
            .count();
        if count != 2 {
            bail!("build {build} 的核心文件不完整（应为 2 个，实际 {count} 个）");
        }
    }

    Ok(Selection {
        files,
        available_builds: available_builds.into_iter().collect(),
        matched_builds: matched.into_iter().collect(),
    })
}

fn matches_core_file(name: &str, api_dll: &str) -> bool {
    name == api_dll || name == "platform64.dll"
}

fn to_plan(entry: &ArchiveEntry, normalized: &str) -> PlannedArchiveFile {
    PlannedArchiveFile {
        archive_name: entry.filename.clone(),
        destination: normalized.split('/').collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> ArchiveEntry {
        ArchiveEntry {
            filename: name.into(),
            offset: 0,
            compressed_size: 1,
            uncompressed_size: 1,
        }
    }

    #[test]
    fn selects_only_existing_builds() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join(r"bin\100")).unwrap();
        let entries = vec![
            entry("lgc_api2.dll"),
            entry("platform64.dll"),
            entry("bin/100/bin64/lgc_api2.dll"),
            entry("bin/100/bin64/platform64.dll"),
            entry("bin/200/bin64/lgc_api2.dll"),
            entry("bin/200/bin64/platform64.dll"),
        ];
        let selected = select_archive_files(&entries, temp.path(), "lgc_api2.dll").unwrap();
        assert_eq!(selected.available_builds, ["100", "200"]);
        assert_eq!(selected.matched_builds, ["100"]);
        assert_eq!(selected.files.len(), 4);
    }

    #[test]
    fn selects_wgc_core_files() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join(r"bin\100")).unwrap();
        let entries = vec![
            entry("wgc_api.dll"),
            entry("platform64.dll"),
            entry("bin/100/bin64/wgc_api.dll"),
            entry("bin/100/bin64/platform64.dll"),
        ];
        let selected = select_archive_files(&entries, temp.path(), "wgc_api.dll").unwrap();
        assert_eq!(selected.matched_builds, ["100"]);
        assert_eq!(selected.files.len(), 4);
    }
}
