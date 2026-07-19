use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use gc_download::types::{Game, Manifest};

const PARTS: [&str; 4] = ["client", "hotfix", "locale", "sdcontent"];

pub fn render_game_info(game: &Game, manifest: &Manifest) -> Result<String> {
    let latest = manifest
        .latest_version
        .as_deref()
        .context("更新清单中没有最新版本")?;
    let update_url = game.api_base.trim_end_matches("/api/v1");
    let last_check = windows_filetime_now()?;

    let mut versions = String::new();
    for name in PARTS {
        let version = manifest
            .patches
            .get(name)
            .map(|part| part.version_to.as_str())
            .filter(|value| !value.is_empty())
            .unwrap_or(latest);
        versions.push_str(&format!(
            "            <version installed=\"{version}\" available=\"{version}\" name=\"{name}\"/>\n"
        ));
    }

    Ok(format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<protocol wgc_publisher_id="lesta" version="2.17" name="game_info">
    <game>
        <id>MK.RU.PRODUCTION</id>
        <index>0</index>
        <installed>true</installed>
        <localization>RU</localization>
        <content_localizations>
            <content_localization realm="ru">ru</content_localization>
        </content_localizations>
        <client_type>high</client_type>
        <show_guide>false</show_guide>
        <update_urls>
            <value>{update_url}/</value>
        </update_urls>
        <corrupt_parts/>
        <part_versions last_check="{last_check}">
{versions}        </part_versions>
        <parameters>
            <value name="preinstall_balloon_shown">false</value>
        </parameters>
        <dlc/>
        <in_game_overlay>true</in_game_overlay>
        <accepted_preinstalls/>
        <available_content_languages>
            <language_id>ru</language_id>
        </available_content_languages>
    </game>
</protocol>
"#
    ))
}

fn windows_filetime_now() -> Result<u64> {
    let unix = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok((unix.as_secs() + 11_644_473_600) * 10_000_000 + unix.subsec_nanos() as u64 / 100)
}
