//! Explicit stable-release checks for Folio. Installation remains a user-confirmed Finder action.
use super::{
    Page, SettingsPanel,
    rows::{card, text_button, two_controls},
};
use crate::{
    assets::Icon,
    build_info::{SOURCE_URL, VERSION},
    platform::http,
    theme,
};
use gpui::{AnyElement, ClickEvent, Context, div, prelude::*};
use rust_i18n::t;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Default, Clone)]
pub(super) enum State {
    #[default]
    Idle,
    Checking,
    Current,
    Available(Asset),
    Downloading,
    Ready(PathBuf),
    Failed(String),
}

#[derive(Clone)]
pub(super) struct Asset {
    version: String,
    name: String,
    url: String,
    sha: String,
    size: u64,
}

fn version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut result = [0; 3];
    for number in &mut result {
        let part = parts.next()?;
        *number = part.parse().ok()?;
        if number.to_string() != part {
            return None;
        }
    }
    parts.next().is_none().then_some(result)
}

fn release(body: &str, installed: &str, arch: &str) -> Result<State, String> {
    let json: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let bad = "GitHub release metadata";
    if json["draft"] != false || json["prerelease"] != false {
        return Err(bad.into());
    }
    let tag = json["tag_name"].as_str().ok_or(bad)?;
    if version(tag).ok_or(bad)? <= version(installed).ok_or(bad)? {
        return Ok(State::Current);
    }
    let v = tag.trim_start_matches('v');
    let name = format!("Folio-{v}-macOS-{arch}.zip");
    let url = format!("{SOURCE_URL}/releases/download/{tag}/{name}");
    let item = json["assets"]
        .as_array()
        .ok_or(bad)?
        .iter()
        .find(|a| a["name"] == name && a["browser_download_url"] == url)
        .ok_or_else(|| format!("GitHub · {name}"))?;
    let sha = item["digest"]
        .as_str()
        .and_then(|x| x.strip_prefix("sha256:"))
        .filter(|x| x.len() == 64 && x.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("SHA-256")?;
    let size = item["size"]
        .as_u64()
        .filter(|n| (1..=512 * 1024 * 1024).contains(n))
        .ok_or(bad)?;
    Ok(State::Available(Asset {
        version: v.into(),
        name,
        url,
        sha: sha.to_ascii_lowercase(),
        size,
    }))
}

fn check() -> Result<State, String> {
    let body = http::get_text(
        "https://api.github.com/repos/HapochkaV/Folio/releases/latest",
        &["Accept: application/vnd.github+json"],
    )
    .map_err(|e| e.to_string())?;
    release(
        &body,
        VERSION,
        if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x86_64"
        },
    )
}

fn download(asset: Asset) -> Result<State, String> {
    use std::io::{Read, Seek};
    let downloads = arke_platform::macos::user_folder("Downloads")
        .unwrap_or_else(|| arke_platform::paths::home().join("Downloads"));
    let mut temp = std::fs::File::options();
    temp.create_new(true).write(true).read(true);
    let path = downloads.join(format!(".{}.{}.part", asset.name, std::process::id()));
    let mut file = temp.open(&path).map_err(|e| e.to_string())?;
    let result = (|| {
        arke_platform::macos::quarantine_download(&path, &asset.url).map_err(|e| e.to_string())?;
        http::get_resumed_via(
            &asset.url,
            &mut file,
            &mut |done, _| done <= asset.size,
            None,
        )
        .map_err(|e| e.to_string())?;
        file.rewind().map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut buf = [0u8; 32768];
        let mut length = 0u64;
        loop {
            let n = file.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            length += n as u64;
            hash.update(&buf[..n]);
        }
        if length != asset.size || arke_core::format::hex(&hash.finalize()) != asset.sha {
            return Err("SHA-256".into());
        }
        // Publish the verified inode without overwriting an existing download.
        for i in 0..100 {
            let name = if i == 0 {
                asset.name.clone()
            } else {
                format!("{} ({i}).zip", asset.name.trim_end_matches(".zip"))
            };
            let dest = downloads.join(name);
            match std::fs::hard_link(&path, &dest) {
                Ok(()) => return Ok(State::Ready(dest)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err(asset.name.clone())
    })();
    let _ = std::fs::remove_file(&path);
    result
}

fn run(panel: &mut SettingsPanel, cx: &mut Context<SettingsPanel>) {
    let job = match &panel.mac_update {
        State::Checking | State::Downloading => return,
        State::Available(asset) => Some(asset.clone()),
        _ => None,
    };
    panel.mac_update = if job.is_some() {
        State::Downloading
    } else {
        State::Checking
    };
    cx.notify();
    cx.spawn(async move |this, cx| {
        let result = cx
            .background_spawn(async move { job.map_or_else(check, download) })
            .await;
        let _ = this.update(cx, |panel, cx| {
            panel.mac_update = result.unwrap_or_else(State::Failed);
            cx.notify();
        });
    })
    .detach();
}

pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let state = &p.panel.mac_update;
    let desc = match state {
        State::Idle => t!("settings.version_line", version = VERSION),
        State::Checking => t!("update.checking"),
        State::Current => t!("update.up_to_date"),
        State::Available(a) => std::borrow::Cow::Owned(
            t!("update.available", version = &a.version).replace("Arke", "Folio"),
        ),
        State::Downloading => t!("update.downloading_short"),
        State::Ready(_) => t!("mac.update_install"),
        State::Failed(msg) => t!("update.failed", error = msg),
    };
    let action = match state {
        State::Checking | State::Downloading => div().into_any_element(),
        State::Ready(path) => {
            let path = path.clone();
            text_button(
                "reveal-update",
                t!("shelf.show_in_folder"),
                move |_, _, _| {
                    let _ = std::process::Command::new("/usr/bin/open")
                        .arg("-R")
                        .arg(&path)
                        .spawn();
                },
            )
        }
        _ => text_button(
            "check-folio",
            if matches!(state, State::Available(_)) {
                t!("mac.download")
            } else {
                t!("update.check")
            },
            cx.listener(|panel, _: &ClickEvent, _, cx| run(panel, cx)),
        ),
    };
    let notes = text_button("folio-releases", t!("update.notes"), |_, _, cx| {
        super::super::update_page::open_url(
            "https://github.com/HapochkaV/Folio/releases/latest",
            cx,
        );
    });
    card(
        Icon::Info,
        t!("update.title"),
        Some(desc),
        two_controls(notes, theme::s_8(), action),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_update_only_accepts_new_stable_matching_assets() {
        let name = "Folio-0.1.10-macOS-arm64.zip";
        let mut data = serde_json::json!({"draft":false,"prerelease":false,"tag_name":"0.1.10",
            "assets":[{"name": name, "size":123,"digest":format!("sha256:{}", "a".repeat(64)),
            "browser_download_url":format!("{SOURCE_URL}/releases/download/0.1.10/{name}")}]});
        let parse = |d: &serde_json::Value| release(&d.to_string(), "0.1.9", "arm64");
        assert!(matches!(parse(&data), Ok(State::Available(_))));
        assert!(matches!(
            release(&data.to_string(), "0.2.0", "arm64"),
            Ok(State::Current)
        ));
        assert!(release(&data.to_string(), "0.1.9", "x86_64").is_err());
        assert!(version("0.2.0-rc.1").is_none());
        data["prerelease"] = true.into();
        assert!(parse(&data).is_err());
        data["prerelease"] = false.into();
        data["assets"][0]["digest"] = "sha256:short".into();
        assert!(parse(&data).is_err());
    }
}
