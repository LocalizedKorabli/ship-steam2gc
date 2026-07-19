#[cfg(not(windows))]
compile_error!("korabley-steam2lgc only supports Windows");

mod backup;
mod game_info;
mod lgc;
mod plan;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use gc_download::api::{get_manifest, resolve_game};
use gc_download::remote_file::RemoteFile;
use gc_download::sevenz::{extract_entry, parse_archive_index};
use gc_download::types::Backend;

use backup::{apply_staged_files, Backup};
use game_info::render_game_info;
use plan::{select_archive_files, PlannedArchiveFile};

const GAME_ID: &str = "MK.RU.PRODUCTION";
const APP_TYPE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<protocol version="3.0" name="app_type">
 <app_type>high</app_type>
 <switch_to_type>high</switch_to_type>
</protocol>
"#;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Convert a Steam Mir Korabley client for Lesta Game Center"
)]
struct Cli {
    /// Game conversion workflow
    #[arg(long, value_enum, default_value_t = GameKind::Mk)]
    game: GameKind,

    /// Steam game installation directory
    game_dir: Option<PathBuf>,

    /// Lesta Game Center directory (the directory containing lgc.exe)
    #[arg(long)]
    lgc_dir: Option<PathBuf>,

    /// Continue without prompting when no archive build matches the Steam client
    #[arg(long)]
    force_no_build: bool,
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum GameKind {
    #[default]
    Mk,
    Wows,
}

#[tokio::main]
async fn main() {
    let interactive = std::env::args_os().len() == 1;
    let result = async {
        let mut cli = match Cli::try_parse() {
            Ok(cli) => cli,
            Err(error) => {
                error.print()?;
                if interactive {
                    pause();
                }
                std::process::exit(error.exit_code());
            }
        };
        if cli.game_dir.is_none() && matches!(cli.game, GameKind::Mk) {
            cli.game_dir = Some(prompt_game_dir()?);
        }
        run(cli).await
    }
    .await;

    match result {
        Ok(()) => {
            if interactive {
                println!("\n按回车键退出...");
                pause();
            }
        }
        Err(error) => {
            eprintln!("\n错误: {error:#}");
            if interactive {
                eprintln!("\n按回车键退出...");
                pause();
            }
            std::process::exit(1);
        }
    }
}

async fn run(cli: Cli) -> Result<()> {
    match cli.game {
        GameKind::Mk => run_korabley(cli).await,
        GameKind::Wows => {
            bail!("World of Warships 转换流程尚未实现")
        }
    }
}

async fn run_korabley(cli: Cli) -> Result<()> {
    let game_dir = cli.game_dir.context("未指定游戏目录")?;
    validate_game_dir(&game_dir)?;
    let lgc_api = lgc::find_lgc_api(cli.lgc_dir.as_deref())?;

    println!("正在读取 {GAME_ID} 最新版本...");
    let game = resolve_game(Backend::Lgc, GAME_ID, None)
        .await
        .context("无法从 LGC showroom 找到 MK.RU.PRODUCTION")?;
    let manifest = get_manifest(Backend::Lgc, &game.api_base, &game.app_id)
        .await
        .context("无法读取 LGC 更新清单")?;
    let latest = manifest
        .latest_version
        .as_deref()
        .context("LGC 更新清单未提供最新版本")?;
    println!("LGC 最新版本: {latest}");

    let locale = manifest
        .patches
        .get("locale")
        .context("更新清单中没有 locale 分包")?;
    let package = locale.files.first().context("locale 分包没有归档文件")?;
    let package_url = package
        .download_url
        .as_deref()
        .context("locale 分包没有下载地址")?;

    println!("正在读取 locale 归档索引...");
    let mut remote = RemoteFile::new(package_url).context("无法打开远程 locale 归档")?;
    let entries = parse_archive_index(&mut remote).context("无法解析 locale 归档索引")?;
    let selection = select_archive_files(&entries, &game_dir)?;

    if selection.available_builds.is_empty() {
        bail!("locale 归档中未找到任何 build 版核心文件");
    }
    println!("归档 build: {}", selection.available_builds.join(", "));
    if selection.matched_builds.is_empty() {
        eprintln!(
            "\n警告：Steam 客户端未匹配到 LGC 最新版本中的任何 build。\n\
             转换可能不会成功。建议先通过 Steam 更新客户端，再重新运行本工具。\n\
             如果继续，只会替换不位于 bin/<build> 下的核心文件。"
        );
        if !cli.force_no_build && !confirm("仍要继续吗？ [y/N] ")? {
            bail!("用户取消操作");
        }
    } else {
        println!("将覆盖匹配 build: {}", selection.matched_builds.join(", "));
    }

    let staging = game_dir.join(".steam2lgc-staging");
    if staging.exists() {
        fs::remove_dir_all(&staging).context("无法清理上次遗留的暂存目录")?;
    }
    fs::create_dir_all(&staging).context("无法创建暂存目录")?;

    let result = stage_all(
        &mut remote,
        &selection.files,
        &staging,
        &lgc_api,
        &render_game_info(&game, &manifest)?,
    );
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    let mut relative_paths: Vec<PathBuf> = selection
        .files
        .iter()
        .map(|item| item.destination.clone())
        .collect();
    relative_paths.extend([
        PathBuf::from("app_type.xml"),
        PathBuf::from("lgc_api.exe"),
        PathBuf::from("game_info.xml"),
    ]);

    let backup = Backup::create(&game_dir, &relative_paths)?;
    println!("备份目录: {}", backup.root().display());
    apply_staged_files(&staging, &game_dir, &relative_paths, &backup)?;
    fs::remove_dir_all(&staging).context("无法删除暂存目录")?;

    println!(
        "转换完成：写入 {} 个文件，备份了 {} 个原文件。",
        relative_paths.len(),
        backup.file_count()
    );
    Ok(())
}

fn stage_all(
    remote: &mut RemoteFile,
    files: &[PlannedArchiveFile],
    staging: &Path,
    lgc_api: &Path,
    game_info: &str,
) -> Result<()> {
    for item in files {
        println!("下载 {}", item.archive_name);
        let bytes = extract_entry(remote, &item.archive_name)
            .with_context(|| format!("无法从归档提取 {}", item.archive_name))?;
        write_staged(staging, &item.destination, &bytes)?;
    }
    write_staged(staging, Path::new("app_type.xml"), APP_TYPE_XML.as_bytes())?;
    fs::copy(lgc_api, staging.join("lgc_api.exe"))
        .with_context(|| format!("无法复制 {}", lgc_api.display()))?;
    write_staged(staging, Path::new("game_info.xml"), game_info.as_bytes())?;
    Ok(())
}

fn write_staged(root: &Path, relative: &Path, data: &[u8]) -> Result<()> {
    let destination = root.join(relative);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&destination, data)
        .with_context(|| format!("无法写入暂存文件 {}", destination.display()))
}

fn validate_game_dir(path: &Path) -> Result<()> {
    if !path.is_dir() {
        bail!("游戏目录不存在或不是目录: {}", path.display());
    }
    if !path.join("Korabli.exe").is_file()
        || !path.join("bin").is_dir()
        || !path.join("steam_api64.dll").is_file()
    {
        bail!(
            "{} 不是有效的 Steam Mir Korabley 目录（需要 Korabli.exe、bin 和 steam_api64.dll）",
            path.display()
        );
    }
    Ok(())
}

fn confirm(prompt: &str) -> Result<bool> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

fn prompt_game_dir() -> Result<PathBuf> {
    println!("《Мир кораблей》Steam 客户端转 LGC 工具\n");
    print!("请输入 Steam 客户端目录: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let trimmed = input.trim().trim_matches('"');
    if trimmed.is_empty() {
        bail!("未输入游戏目录");
    }
    Ok(PathBuf::from(trimmed))
}

fn pause() {
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}
