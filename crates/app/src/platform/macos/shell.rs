//! Arke file operations and macOS system services.
use crate::shell::{
    ClipboardFiles, FileOp, KnownFolder, OpOutcome, OpProgress, Place, PlaceKind, SettledOp, Shell,
    ShellError, ShellMenu, ShellMenuEntry, Undo, WindowRef,
};
use arke_platform::macos::{self, volumes};
use arke_platform::unix::time::{LocalTime, local_time};
use rust_i18n::t;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub(crate) struct SystemShell;

// Shell instances are stateless in Arke. The pasteboard and active sessions are process-wide.
static CUT: parking_lot::Mutex<Option<u32>> = parking_lot::Mutex::new(None);
static MENUS: std::sync::LazyLock<
    parking_lot::Mutex<std::collections::HashMap<u64, Vec<PathBuf>>>,
> = std::sync::LazyLock::new(Default::default);
fn launch(args: &[&str], paths: &[PathBuf]) -> Result<(), ShellError> {
    let status = std::process::Command::new("/usr/bin/open")
        .args(args)
        .arg("--")
        .args(paths)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("open: {status}")).into())
    }
}
fn local(time: SystemTime) -> Option<LocalTime> {
    // Round toward minus infinity for timestamps before 1970.
    let secs = match time.duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).ok()?,
        Err(e) => {
            let d = e.duration();
            -i64::try_from(d.as_secs()).ok()? - i64::from(d.subsec_nanos() != 0)
        }
    };
    local_time(secs)
}

fn calendar(t: LocalTime, with_time: bool) -> String {
    let date = format!("{:02}.{:02}.{:04}", t.day, t.month, t.year);
    if with_time {
        format!("{date} {:02}:{:02}", t.hour, t.minute)
    } else {
        date
    }
}

// Compare local calendar days, including across DST and New Year.
fn smart_date(t: LocalTime, now: LocalTime) -> String {
    let day = |v: LocalTime| {
        arke_core::time::days_from_civil(i64::from(v.year), i64::from(v.month), i64::from(v.day))
    };
    let clock = || format!("{:02}:{:02}", t.hour, t.minute);
    match day(now) - day(t) {
        0 => t!("time.today", time = clock()).into_owned(),
        1 => t!("time.yesterday", time = clock()).into_owned(),
        _ => format!("{:02}.{:02}.{:02}", t.day, t.month, t.year.rem_euclid(100)),
    }
}

impl Shell for SystemShell {
    fn file_details(&self, path: &Path) -> crate::shell::FileDetails {
        use std::os::unix::fs::MetadataExt;
        std::fs::symlink_metadata(path).map_or_default(|meta| crate::shell::FileDetails {
            accessed: meta.accessed().ok(),
            size_on_disk: meta.blocks().checked_mul(512),
        })
    }

    fn default_app(&self, path: &Path) -> Option<String> {
        macos::default_application(path)
    }

    fn choose_app(&self, path: &Path, _: Option<WindowRef>) -> Result<(), ShellError> {
        let request = crate::shell::PickRequest {
            title: t!("props.act_open_with").into_owned(),
            filter_name: t!("mac.applications").into_owned(),
            patterns: "*.app".into(),
            folder: Some(PathBuf::from("/Applications")),
        };
        if let Some(app) = macos::pick(&request)? {
            self.run_with_files(&app, &[path.to_owned()])?;
        }
        Ok(())
    }

    fn format_time(&self, time: SystemTime) -> String {
        local(time).map_or_default(|t| calendar(t, true))
    }

    fn format_time_short(&self, time: SystemTime) -> String {
        local(time).map_or_default(|t| {
            local(SystemTime::now()).map_or_else(|| calendar(t, false), |now| smart_date(t, now))
        })
    }

    fn local_parts(&self, time: SystemTime) -> Option<[u16; 6]> {
        let t = local(time)?;
        Some([
            u16::try_from(t.year).ok()?,
            u16::try_from(t.month).ok()?,
            u16::try_from(t.day).ok()?,
            u16::try_from(t.hour).ok()?,
            u16::try_from(t.minute).ok()?,
            u16::try_from(t.second).ok()?,
        ])
    }

    fn recycle_bin(
        &self,
        found: &mut dyn FnMut(Vec<crate::shell::RecycledItem>) -> bool,
    ) -> Result<(), ShellError> {
        let rows = macos::bin::list().map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                std::io::Error::new(e.kind(), t!("mac.trash_access").into_owned())
            } else {
                e
            }
        })?;
        let mut rows = rows.into_iter();
        while rows.len() > 0 {
            if !found(rows.by_ref().take(256).collect()) {
                break;
            }
        }
        Ok(())
    }

    fn recycle_purge(
        &self,
        items: &[crate::shell::RecycledItem],
        progress: &OpProgress,
    ) -> Result<OpOutcome, ShellError> {
        super::file_ops::purge(items, progress)
    }

    fn load_places(&self) -> Vec<Place> {
        let home = arke_platform::paths::home();
        let mut places = vec![Place {
            label: home.file_name().map_or_else(
                || t!("place.profile").into_owned(),
                |n| n.to_string_lossy().into_owned(),
            ),
            path: home.clone(),
            kind: PlaceKind::Folder(KnownFolder::Profile),
        }];
        for (dir, key, kind) in [
            ("Desktop", "place.desktop", KnownFolder::Desktop),
            ("Documents", "place.documents", KnownFolder::Documents),
            ("Downloads", "place.downloads", KnownFolder::Downloads),
            ("Pictures", "place.pictures", KnownFolder::Pictures),
            ("Music", "place.music", KnownFolder::Music),
            ("Movies", "place.videos", KnownFolder::Videos),
        ] {
            let path = macos::user_folder(dir).unwrap_or_else(|| home.join(dir));
            if path.is_dir() {
                places.push(Place {
                    label: t!(key).into_owned(),
                    path,
                    kind: PlaceKind::Folder(kind),
                });
            }
        }
        for (path, key) in [
            (PathBuf::from("/Applications"), "mac.applications"),
            (PathBuf::from("/System/Applications"), "mac.system_apps"),
            (home.join("Applications"), "mac.user_apps"),
        ] {
            if path.is_dir() {
                places.push(Place {
                    label: t!(key).into_owned(),
                    path,
                    kind: PlaceKind::Folder(KnownFolder::Applications),
                });
            }
        }
        for (path, remote) in volumes::visible() {
            let label = path.file_name().map_or_else(
                || t!("drive.root").into_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
            let space = (!remote).then(|| volumes::space(&path)).flatten();
            places.push(Place {
                label,
                path,
                kind: PlaceKind::Drive { remote, space },
            });
        }
        places
    }
    fn disk_spaces(&self, roots: &[PathBuf]) -> Vec<(PathBuf, (u64, u64))> {
        roots
            .iter()
            .filter(|p| self.is_local_disk(p))
            .filter_map(|p| Some((p.clone(), volumes::space(p)?)))
            .collect()
    }
    fn is_local_disk(&self, path: &Path) -> bool {
        volumes::volume(path).is_some_and(|m| !m.1)
    }
    fn is_fixed_disk(&self, path: &Path) -> bool {
        volumes::volume(path).is_some_and(|(p, remote)| !remote && !p.starts_with("/Volumes"))
    }
    fn start_drag_out(
        &self,
        paths: &[PathBuf],
        offers: crate::shell::DragOffers,
        after_lost_press: bool,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> Option<flume::Receiver<crate::shell::DragOutEnd>> {
        super::drag_out::start(paths, offers, after_lost_press, window, cx)
    }

    fn open_many(
        &self,
        paths: &[PathBuf],
        _sort: Option<arke_core::SortSpec>,
    ) -> Vec<(PathBuf, ShellError)> {
        let mut failed = Vec::new();
        for group in crate::shell::open_groups(paths, macos::application_path) {
            // Launch Services resolves each URL. Keep the argv size below Darwin's limit,
            // even for long file names. Retrying a partial failure could reopen documents.
            for batch in group.chunks(128) {
                if let Err(error) = launch(&[], batch) {
                    let reason = error.to_string();
                    failed.extend(
                        batch.iter().map(|path| {
                            (path.clone(), std::io::Error::other(reason.clone()).into())
                        }),
                    );
                }
            }
        }
        failed
    }

    fn open(&self, path: &Path, _sort: Option<arke_core::SortSpec>) -> Result<(), ShellError> {
        launch(&[], &[path.into()])
    }
    fn reveal_in_explorer(&self, path: &Path, select: bool) -> Result<(), ShellError> {
        launch(
            if select { &["-R"] } else { &["-a", "Finder"] },
            &[path.into()],
        )
    }
    fn open_terminal(&self, dir: &Path) -> Result<(), ShellError> {
        launch(&["-a", "Terminal"], &[dir.into()])
    }
    fn run_with_files(&self, program: &Path, files: &[PathBuf]) -> Result<(), ShellError> {
        let program = program
            .to_str()
            .ok_or(std::io::ErrorKind::InvalidInput)
            .map_err(std::io::Error::from)?;
        launch(&["-a", program], files)
    }
    fn expand_env(&self, input: &str) -> String {
        let home = arke_platform::paths::home();
        arke_platform::unix::env::expand(
            input,
            |name| std::env::var(name).ok(),
            &home.to_string_lossy(),
        )
    }

    fn file_op(&self, op: &FileOp, _owner: Option<WindowRef>) -> Result<OpOutcome, ShellError> {
        super::file_ops::run(op, &Arc::default()).0
    }

    fn file_op_undoable(
        &self,
        op: &FileOp,
        _owner: Option<WindowRef>,
    ) -> (Result<OpOutcome, ShellError>, Option<Undo>) {
        super::file_ops::run(op, &Arc::default())
    }

    fn file_op_tracked(
        &self,
        op: &FileOp,
        _owner: Option<WindowRef>,
        progress: &Arc<OpProgress>,
    ) -> (Result<OpOutcome, ShellError>, Option<Undo>) {
        super::file_ops::run(op, progress)
    }

    fn file_op_settled(
        &self,
        op: &SettledOp,
        _owner: Option<WindowRef>,
        progress: &Arc<OpProgress>,
    ) -> (Result<OpOutcome, ShellError>, Option<Undo>) {
        super::file_ops::run_settled(op, progress)
    }

    fn undo(&self, undo: &Undo, _owner: Option<WindowRef>) -> Result<OpOutcome, ShellError> {
        super::file_ops::undo(undo, &Arc::default())
    }

    fn undo_tracked(
        &self,
        undo: &Undo,
        _owner: Option<WindowRef>,
        progress: &Arc<OpProgress>,
    ) -> Result<OpOutcome, ShellError> {
        super::file_ops::undo(undo, progress)
    }

    fn set_clipboard_files(&self, files: &ClipboardFiles) -> Result<u32, ShellError> {
        let seq = macos::write(&files.paths, None)?;
        *CUT.lock() = files.cut.then_some(seq);
        Ok(seq)
    }
    fn clipboard_files(&self) -> Result<Option<(ClipboardFiles, u32)>, ShellError> {
        Ok(macos::files().map(|(paths, seq)| {
            (
                ClipboardFiles {
                    paths,
                    cut: *CUT.lock() == Some(seq),
                },
                seq,
            )
        }))
    }
    fn clipboard_seq(&self) -> u32 {
        macos::sequence()
    }
    fn clipboard_has_files(&self) -> bool {
        macos::has_files()
    }
    fn clear_clipboard_if(&self, seq: u32) {
        macos::clear(seq);
    }
    fn set_clipboard_text(&self, text: &str) -> Result<(), ShellError> {
        macos::write(&[], Some(text))?;
        Ok(())
    }
    fn file_icon(&self, path: &Path, size: u32) -> Option<arke_core::thumbs::Thumbnail> {
        Some(macos::bitmap(path, None, (size, size)).ok()?.image)
    }
    fn render_pdf(
        &self,
        path: &Path,
        page: u32,
        max: (u32, u32),
    ) -> Result<crate::shell::PdfRender, ShellError> {
        Ok(macos::bitmap(path, Some(page), max)?)
    }
    fn pick_file(
        &self,
        request: &crate::shell::PickRequest,
        _owner: Option<WindowRef>,
    ) -> Result<Option<PathBuf>, ShellError> {
        Ok(macos::pick(request)?)
    }
    fn shortcut_target(&self, path: &Path) -> Option<(PathBuf, bool)> {
        let target = path.read_link().ok()?;
        let target = path.parent()?.join(target);
        let target = target.canonicalize().unwrap_or(target);
        let dir = target.is_dir();
        Some((target, dir))
    }
    fn decode_ansi(&self, bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }
    fn shell_menu(
        &self,
        paths: &[PathBuf],
        _background: bool,
        _extended: bool,
    ) -> Result<ShellMenu, ShellError> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        if paths.is_empty() {
            return Ok(ShellMenu::default());
        }
        let session = NEXT.fetch_add(1, Ordering::Relaxed);
        MENUS.lock().insert(session, paths.to_vec());
        let entry = ShellMenuEntry::Item {
            id: 1,
            verb: None,
            label: t!("menu.reveal_in_file_manager").into_owned(),
            access: None,
            enabled: true,
            checked: false,
            default: false,
            icon: None,
        };
        Ok(ShellMenu {
            session,
            entries: vec![entry],
            ..Default::default()
        })
    }
    fn invoke_shell_menu(
        &self,
        session: u64,
        id: u32,
        _client_point: (i32, i32),
        _owner: Option<WindowRef>,
    ) -> Result<(), ShellError> {
        let paths = MENUS
            .lock()
            .remove(&session)
            .filter(|_| id == 1)
            .ok_or(ShellError::Unsupported)?;
        launch(&["-R"], &paths)
    }
    fn release_shell_menu(&self, session: u64) {
        MENUS.lock().remove(&session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_calendar_formats_local_days() {
        let t = local(UNIX_EPOCH - std::time::Duration::from_millis(1)).unwrap();
        assert_eq!(t.second, 59);
        let t = LocalTime {
            year: 2026,
            month: 3,
            day: 7,
            hour: 9,
            minute: 5,
            ..t
        };
        assert_eq!(calendar(t, false), "07.03.2026");
        assert_eq!(calendar(t, true), "07.03.2026 09:05");
        assert_eq!(smart_date(t, t), t!("time.today", time = "09:05"));
        assert_eq!(smart_date(t, LocalTime { day: 9, ..t }), "07.03.26");
        let jan = LocalTime {
            day: 1,
            month: 1,
            ..t
        };
        let dec = LocalTime {
            day: 31,
            month: 12,
            year: 2025,
            ..t
        };
        assert_eq!(smart_date(dec, jan), t!("time.yesterday", time = "09:05"));
        assert_eq!(smart_date(jan, dec), "01.01.26");
    }
}
