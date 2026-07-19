#[cfg(not(windows))]
compile_error!("ship-steam2gc only supports Windows");

mod backup;
mod config;
mod detector;
mod game_info;
mod i18n;
mod lgc;
mod output;
mod plan;
mod tui;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use anyhow::{bail, Context, Result};
use clap::{Parser, ValueEnum};
use gc_download::api::{get_manifest, resolve_game};
use gc_download::remote_file::RemoteFile;
use gc_download::sevenz::{extract_entry, parse_archive_index};
use gc_download::types::Backend;

use backup::{apply_staged_files, restore_backup, Backup};
use config::{Config, StoredGame};
use game_info::{render_game_info, GameInfoProfile, MK_PROFILE, WOWS_PROFILE};
use i18n::{Language, Text};
use output::{LogEvent, Reporter};
use plan::{select_archive_files, PlannedArchiveFile};
use tui::TuiAction;

const APP_TYPE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<protocol version="3.0" name="app_type">
 <app_type>high</app_type>
 <switch_to_type>high</switch_to_type>
</protocol>
"#;

#[derive(Clone, Debug, Parser)]
#[command(
    version,
    about = "Convert Steam ship-game clients for use by their GameCenter"
)]
struct Cli {
    /// Game conversion workflow
    #[arg(long, value_enum, default_value_t = GameKind::Mk)]
    game: GameKind,

    /// Steam game installation directory
    game_dir: Option<PathBuf>,

    /// Interface and log language
    #[arg(long, value_enum)]
    language: Option<Language>,

    /// Restore this backup directory instead of converting
    #[arg(long, value_name = "BACKUP_DIR")]
    restore: Option<PathBuf>,

    /// Lesta Game Center directory (the directory containing lgc.exe)
    #[arg(long)]
    lgc_dir: Option<PathBuf>,

    /// Wargaming.net Game Center directory (the directory containing wgc.exe)
    #[arg(long)]
    wgc_dir: Option<PathBuf>,

    /// Continue without prompting when no archive build matches the Steam client
    #[arg(long)]
    force_no_build: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub(crate) enum GameKind {
    #[default]
    Mk,
    Wows,
}

#[tokio::main]
async fn main() {
    let interactive = std::env::args_os().len() == 1;
    let mut config = Config::load();
    let mut language = config.language;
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
        if let Some(cli_language) = cli.language {
            language = cli_language;
        }
        if interactive {
            return interactive_session(cli, &mut config, &mut language).await;
        } else if let Some(backup_dir) = cli.restore.take() {
            let game_dir = cli
                .game_dir
                .as_deref()
                .context("GAME_DIR is required with --restore")?;
            return run_restore(game_dir, &backup_dir, language, &Reporter::Console);
        }
        run(cli, language, Reporter::Console).await
    }
    .await;

    match result {
        Ok(()) => {}
        Err(error) => {
            eprintln!("\n{}: {error:#}", language.error());
            if interactive {
                eprintln!("\n{}", language.press_enter());
                pause();
            }
            std::process::exit(1);
        }
    }
}

async fn interactive_session(
    base_cli: Cli,
    config: &mut Config,
    language: &mut Language,
) -> Result<()> {
    loop {
        let Some(selection) = tui::select_workflow(config)? else {
            return Ok(());
        };
        *language = selection.language;
        config.language = *language;
        config.save()?;

        match selection.action {
            TuiAction::Convert { game, game_dir } => {
                let mut cli = base_cli.clone();
                cli.game = game;
                cli.game_dir = Some(game_dir);
                run_in_tui(cli, *language).await?;
            }
            TuiAction::Restore {
                game_dir,
                backup_dir,
            } => restore_in_tui(game_dir, backup_dir, *language).await?,
        }
        *config = Config::load();
    }
}

async fn run_in_tui(cli: Cli, language: Language) -> Result<()> {
    let (sender, receiver) = mpsc::channel();
    let reporter = Reporter::Tui(sender.clone());
    let task = tokio::spawn(async move {
        let result = run(cli, language, reporter)
            .await
            .map_err(|error| format!("{error:#}"));
        let _ = sender.send(LogEvent::Done(result));
    });
    tui::show_logs(language, receiver)?;
    task.await.context("conversion task failed")?;
    Ok(())
}

async fn restore_in_tui(game_dir: PathBuf, backup_dir: PathBuf, language: Language) -> Result<()> {
    let (sender, receiver) = mpsc::channel();
    let reporter = Reporter::Tui(sender.clone());
    let task = tokio::spawn(async move {
        let result = run_restore(&game_dir, &backup_dir, language, &reporter)
            .map_err(|error| format!("{error:#}"));
        let _ = sender.send(LogEvent::Done(result));
    });
    tui::show_logs(language, receiver)?;
    task.await.context("restore task failed")?;
    Ok(())
}

async fn run(cli: Cli, language: Language, reporter: Reporter) -> Result<()> {
    match cli.game {
        GameKind::Mk => run_korabley(cli, language, reporter).await,
        GameKind::Wows => run_wows(cli, language, reporter).await,
    }
}

async fn run_korabley(cli: Cli, language: Language, reporter: Reporter) -> Result<()> {
    let api = lgc::find_lgc_api(cli.lgc_dir.as_deref())?;
    run_conversion(
        cli,
        language,
        reporter,
        ConversionProfile {
            kind: GameKind::Mk,
            stored_game: StoredGame::Mk,
            backend: Backend::Lgc,
            game_id: "MK.RU.PRODUCTION",
            center_name: "Lesta Game Center",
            api_dll: "lgc_api2.dll",
            api_exe_name: "lgc_api.exe",
            api_exe: api,
            game_info: &MK_PROFILE,
        },
    )
    .await
}

async fn run_wows(cli: Cli, language: Language, reporter: Reporter) -> Result<()> {
    let api = lgc::find_wgc_api(cli.wgc_dir.as_deref())?;
    run_conversion(
        cli,
        language,
        reporter,
        ConversionProfile {
            kind: GameKind::Wows,
            stored_game: StoredGame::Wows,
            backend: Backend::Wgc,
            game_id: "WOWS.WW.PRODUCTION",
            center_name: "Wargaming.net Game Center",
            api_dll: "wgc_api.dll",
            api_exe_name: "wgc_api.exe",
            api_exe: api,
            game_info: &WOWS_PROFILE,
        },
    )
    .await
}

struct ConversionProfile {
    kind: GameKind,
    stored_game: StoredGame,
    backend: Backend,
    game_id: &'static str,
    center_name: &'static str,
    api_dll: &'static str,
    api_exe_name: &'static str,
    api_exe: PathBuf,
    game_info: &'static GameInfoProfile,
}

async fn run_conversion(
    cli: Cli,
    language: Language,
    reporter: Reporter,
    profile: ConversionProfile,
) -> Result<()> {
    let text = Text::new(language);
    let game_dir = cli.game_dir.context("未指定游戏目录")?;
    validate_game_dir(&game_dir, profile.kind, language)?;

    reporter.info(text.loading_latest(profile.game_id));
    let game = resolve_game(profile.backend, profile.game_id, None)
        .await
        .with_context(|| format!("无法从 GameCenter showroom 找到 {}", profile.game_id))?;
    let manifest = get_manifest(profile.backend, &game.api_base, &game.app_id)
        .await
        .context("无法读取 GameCenter 更新清单")?;
    let latest = manifest
        .latest_version
        .as_deref()
        .context("LGC 更新清单未提供最新版本")?;
    reporter.info(text.latest(profile.center_name, latest));

    let locale = manifest
        .patches
        .get("locale")
        .context("更新清单中没有 locale 分包")?;
    let package = locale.files.first().context("locale 分包没有归档文件")?;
    let package_url = package
        .download_url
        .as_deref()
        .context("locale 分包没有下载地址")?;

    reporter.info(text.reading_archive());
    let mut remote = RemoteFile::new(package_url).context("无法打开远程 locale 归档")?;
    let entries = parse_archive_index(&mut remote).context("无法解析 locale 归档索引")?;
    let selection = select_archive_files(&entries, &game_dir, profile.api_dll)?;

    if selection.available_builds.is_empty() {
        bail!("locale 归档中未找到任何 build 版核心文件");
    }
    reporter.info(text.archive_builds(&selection.available_builds.join(", ")));
    if selection.matched_builds.is_empty() {
        reporter.warning(text.no_build_warning());
        if !cli.force_no_build && !reporter.confirm(text.continue_prompt())? {
            bail!("{}", text.cancelled());
        }
    } else {
        reporter.info(text.matched_builds(&selection.matched_builds.join(", ")));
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
        &profile,
        &render_game_info(&game, &manifest, profile.game_info)?,
        language,
        &reporter,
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
        PathBuf::from(profile.api_exe_name),
        PathBuf::from("game_info.xml"),
    ]);

    let backup = Backup::create(&game_dir, &relative_paths)?;
    reporter.info(text.backup_path(&backup.root().display().to_string()));
    apply_staged_files(&staging, &game_dir, &relative_paths, &backup)?;
    fs::remove_dir_all(&staging).context("无法删除暂存目录")?;
    Config::record_installed_client(profile.stored_game, &game_dir)
        .context("failed to persist the converted client path")?;

    reporter.info(text.conversion_done(relative_paths.len(), backup.file_count()));
    reporter.info(text.import_installed_game(profile.kind));
    Ok(())
}

fn stage_all(
    remote: &mut RemoteFile,
    files: &[PlannedArchiveFile],
    staging: &Path,
    profile: &ConversionProfile,
    game_info: &str,
    language: Language,
    reporter: &Reporter,
) -> Result<()> {
    let text = Text::new(language);
    for item in files {
        reporter.info(text.downloading(&item.archive_name));
        let bytes = extract_entry(remote, &item.archive_name)
            .with_context(|| format!("无法从归档提取 {}", item.archive_name))?;
        write_staged(staging, &item.destination, &bytes)?;
    }
    write_staged(staging, Path::new("app_type.xml"), APP_TYPE_XML.as_bytes())?;
    fs::copy(&profile.api_exe, staging.join(profile.api_exe_name))
        .with_context(|| format!("无法复制 {}", profile.api_exe.display()))?;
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

fn validate_game_dir(path: &Path, game: GameKind, language: Language) -> Result<()> {
    let text = Text::new(language);
    if !path.is_dir() {
        bail!("{}", text.game_dir_missing(&path.display().to_string()));
    }
    let valid = match game {
        GameKind::Mk => {
            path.join("Korabli.exe").is_file()
                && path.join("bin").is_dir()
                && path.join("steam_api64.dll").is_file()
        }
        GameKind::Wows => {
            path.join("WorldOfWarships.exe").is_file()
                && path.join("bin").is_dir()
                && path.join("steam_api64.dll").is_file()
        }
    };
    if !valid {
        let shown = path.display().to_string();
        bail!(
            "{}",
            match game {
                GameKind::Mk => text.invalid_mk_dir(&shown),
                GameKind::Wows => text.invalid_wows_dir(&shown),
            }
        );
    }
    Ok(())
}

fn run_restore(
    game_dir: &Path,
    backup_dir: &Path,
    language: Language,
    reporter: &Reporter,
) -> Result<()> {
    let text = Text::new(language);
    let report = restore_backup(game_dir, backup_dir)?;
    reporter.info(text.restore_done(report.restored_files, report.removed_files));
    if report.legacy {
        reporter.warning(text.legacy_restore_warning());
    }
    Ok(())
}

fn pause() {
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
}
