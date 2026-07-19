use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use gc_download::types::{Game, Manifest};

const PARTS: [&str; 4] = ["client", "hotfix", "locale", "sdcontent"];

pub struct GameInfoProfile {
    pub id: &'static str,
    pub publisher: &'static str,
    pub protocol_version: &'static str,
    pub localization: &'static str,
    pub content_localizations: &'static str,
    pub available_languages: &'static str,
}

pub const MK_PROFILE: GameInfoProfile = GameInfoProfile {
    id: "MK.RU.PRODUCTION",
    publisher: "lesta",
    protocol_version: "2.17",
    localization: "RU",
    content_localizations:
        "            <content_localization realm=\"ru\">ru</content_localization>",
    available_languages: "            <language_id>ru</language_id>",
};

pub const WOWS_PROFILE: GameInfoProfile = GameInfoProfile {
    id: "WOWS.WW.PRODUCTION",
    publisher: "wargaming",
    protocol_version: "2.16",
    localization: "EN",
    content_localizations: "            <content_localization realm=\"asia\">en</content_localization>\n            <content_localization realm=\"eu\">en</content_localization>\n            <content_localization realm=\"na\">en</content_localization>",
    available_languages: "            <language_id>en</language_id>\n            <language_id>es_mx</language_id>\n            <language_id>pt_br</language_id>\n            <language_id>zh_sg</language_id>",
};

pub fn render_game_info(
    game: &Game,
    manifest: &Manifest,
    profile: &GameInfoProfile,
) -> Result<String> {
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
<protocol wgc_publisher_id="{publisher}" version="{protocol_version}" name="game_info">
    <game>
        <id>{id}</id>
        <index>0</index>
        <installed>true</installed>
        <localization>{localization}</localization>
        <content_localizations>
{content_localizations}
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
{available_languages}
        </available_content_languages>
    </game>
</protocol>
"#,
        publisher = profile.publisher,
        protocol_version = profile.protocol_version,
        id = profile.id,
        localization = profile.localization,
        content_localizations = profile.content_localizations,
        available_languages = profile.available_languages,
    ))
}

fn windows_filetime_now() -> Result<u64> {
    let unix = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok((unix.as_secs() + 11_644_473_600) * 10_000_000 + unix.subsec_nanos() as u64 / 100)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use gc_download::types::{Game, Manifest, PatchPart};

    use super::*;

    fn fixture() -> (Game, Manifest) {
        let game = Game {
            app_id: "WOWS.WW.PRODUCTION".into(),
            api_base: "https://wgus-eu.wargaming.net/api/v1".into(),
            game_name: "World of Warships".into(),
            region_name: "Worldwide".into(),
        };
        let patches = PARTS
            .into_iter()
            .map(|part| {
                (
                    part.to_owned(),
                    PatchPart {
                        part: part.to_owned(),
                        version_from: "0".into(),
                        version_to: "15.6.0.0.12830008".into(),
                        files: Vec::new(),
                    },
                )
            })
            .collect::<HashMap<_, _>>();
        let manifest = Manifest {
            latest_version: Some("15.6.0.0.12830008".into()),
            metadata_version: String::new(),
            chain_id: String::new(),
            patches,
        };
        (game, manifest)
    }

    #[test]
    fn uses_game_center_specific_protocol_versions() {
        let (game, manifest) = fixture();
        let mk = render_game_info(&game, &manifest, &MK_PROFILE).unwrap();
        let wows = render_game_info(&game, &manifest, &WOWS_PROFILE).unwrap();
        assert!(mk.contains(r#"version="2.17""#));
        assert!(mk.contains(r#"wgc_publisher_id="lesta""#));
        assert!(wows.contains(r#"version="2.16""#));
        assert!(wows.contains(r#"wgc_publisher_id="wargaming""#));
        assert!(wows.contains("<id>WOWS.WW.PRODUCTION</id>"));
    }
}
