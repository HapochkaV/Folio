//! System queries. Windows-only facilities still use the common unsupported answers.
pub(crate) use super::super::unported::sys::*;
pub(crate) use arke_platform::locale::text_locale;
use arke_platform::macos::volumes;
pub(crate) use arke_platform::macos::{Keychain as SystemSecrets, double_click_time};
pub(crate) use arke_platform::unix::dav::webdav_transport;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn ui_locale() -> String {
    std::env::var("ARKE_LANG")
        .unwrap_or_else(|_| system_display_locale().unwrap_or("en").to_owned())
}
pub(crate) fn system_display_locale() -> Option<&'static str> {
    arke_platform::macos::system_display_locale()
}
pub(crate) fn user_locale_name() -> String {
    arke_platform::macos::locale(false)
}
pub(crate) fn refresh_ui_settings() {
    crate::theme::set_system_fonts(Some(".SystemUIFont"), Some("Menlo"));
}
pub(crate) fn sync_ui_settings(cx: &mut gpui::App) {
    refresh_ui_settings();
    cx.set_reduce_motion(!crate::motion::enabled());
}
pub(crate) fn clock() -> arke_core::index_query::Clock {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let utc_offset =
        arke_platform::unix::time::local_time(now).map_or(0, |t| i64::from(t.utc_offset));
    arke_core::index_query::Clock { now, utc_offset }
}
pub(crate) fn free_space(path: &Path) -> Option<u64> {
    volumes::space(path).map(|s| s.0)
}
pub(crate) fn fixed_drive_roots() -> Vec<PathBuf> {
    volumes::visible()
        .into_iter()
        .filter_map(|(p, remote)| (!remote && p == Path::new("/")).then_some(p))
        .collect()
}
pub(crate) fn network_drive_roots() -> Vec<PathBuf> {
    volumes::visible()
        .into_iter()
        .filter_map(|(p, remote)| remote.then_some(p))
        .collect()
}
pub(crate) fn mount_points() -> Vec<PathBuf> {
    volumes::mounts().into_iter().map(|m| m.0).collect()
}
pub(crate) fn mount_point_of(path: &Path) -> Option<PathBuf> {
    volumes::volume(path).map(|m| m.0)
}
pub(crate) fn is_network_path(path: &Path) -> bool {
    volumes::volume(path).is_some_and(|m| m.1)
}
pub(crate) fn watch_drives() -> flume::Receiver<crate::platform::DriveEvent> {
    let (tx, rx) = flume::unbounded();
    arke_platform::spawn_thread("macos-volumes", move || {
        let mut known = volumes::visible();
        while !tx.is_disconnected() {
            std::thread::sleep(std::time::Duration::from_secs(3));
            let current = volumes::visible();
            if known != current {
                for (point, _) in known.iter().filter(|m| !current.contains(m)) {
                    let _ = tx.send(crate::platform::DriveEvent::Leaving(point.clone()));
                }
                known = current;
                let _ = tx.send(crate::platform::DriveEvent::Changed);
            }
        }
    });
    rx
}
