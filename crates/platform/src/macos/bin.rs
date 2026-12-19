//! Live view of the user's Trash and local mounted volumes' per-user trashes.
use crate::types::RecycledItem;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::ffi::{CString, OsString, c_char};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

unsafe extern "C" {
    fn arke_finder_trash(size: *mut usize, success: *mut bool) -> *mut u8;
    fn arke_restore_folder(title: *const c_char) -> *mut c_char;
}

static READ_ONLY: AtomicBool = AtomicBool::new(false);

/// Finder-provided listings do not grant permission to move or delete the referenced files.
pub fn read_only() -> bool {
    READ_ONLY.load(Ordering::Acquire)
}

static FINDER: AtomicBool = AtomicBool::new(false);
/// Opt in for this session. macOS owns the separate Automation consent prompt.
pub fn request_finder() {
    FINDER.store(true, Ordering::Release);
}

/// Open Finder's Trash, including on systems where only Finder can read it.
pub fn open_finder() -> io::Result<()> {
    let status = std::process::Command::new("/usr/bin/open")
        .args(["-b", "com.apple.finder", "trash://"])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("Finder: {status}")))
    }
}

/// Finder does not publish original locations in its file URL list. Ask for a destination.
pub fn choose_destination(title: &str) -> io::Result<Option<PathBuf>> {
    let title = CString::new(title)?;
    // SAFETY: title is valid throughout the synchronous panel.
    let p = unsafe { arke_restore_folder(title.as_ptr()) };
    // SAFETY: bridge returns a strdup result or null.
    Ok(unsafe { super::owned(p) }.map(PathBuf::from))
}

fn roots() -> Vec<PathBuf> {
    // SAFETY: returns the effective user ID of this process.
    let uid = unsafe { libc::geteuid() }.to_string();
    let mut roots = vec![crate::paths::home().join(".Trash")];
    for (volume, remote) in super::volumes::visible() {
        if remote || !volume.starts_with("/Volumes") {
            continue;
        }
        let parent = volume.join(".Trashes");
        if fs::symlink_metadata(&parent).is_ok_and(|m| m.is_dir()) {
            roots.push(parent.join(&uid));
        }
    }
    roots
}

fn valid(path: &Path, roots: &[PathBuf]) -> bool {
    path.file_name()
        .is_some_and(|n| n != ".DS_Store" && n != ".localized")
        && path
            .parent()
            .is_some_and(|p| roots.iter().any(|root| p == root))
}

struct Origin {
    device: u64,
    inode: u64,
    original: PathBuf,
    deleted: SystemTime,
}
static ORIGINS: LazyLock<Mutex<HashMap<PathBuf, Origin>>> = LazyLock::new(Default::default);

pub(super) fn remember(original: &Path, now: &Path, meta: &fs::Metadata) {
    ORIGINS.lock().insert(
        now.to_owned(),
        Origin {
            device: meta.dev(),
            inode: meta.ino(),
            original: original.to_owned(),
            deleted: SystemTime::now(),
        },
    );
}

fn row(path: PathBuf, meta: Option<&fs::Metadata>) -> io::Result<RecycledItem> {
    let invalid = || io::Error::from(io::ErrorKind::InvalidData);
    let known = ORIGINS.lock();
    let origin = known
        .get(&path)
        .filter(|o| meta.is_some_and(|m| m.dev() == o.device && m.ino() == o.inode));
    let original = origin.map(|o| o.original.as_path());
    Ok(RecycledItem {
        now: path.to_str().ok_or_else(invalid)?.to_owned(),
        name: original
            .unwrap_or(&path)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(invalid)?
            .to_owned(),
        from: original
            .and_then(Path::parent)
            .map_or_default(Path::to_owned),
        deleted: origin.map(|o| o.deleted),
        size: meta.filter(|m| m.is_file()).map_or(0, fs::Metadata::len),
        is_dir: meta.is_some_and(fs::Metadata::is_dir),
    })
}

fn direct(roots: &[PathBuf]) -> io::Result<Vec<RecycledItem>> {
    let mut items = Vec::new();
    for root in roots {
        match fs::symlink_metadata(root) {
            Ok(meta) if !meta.is_dir() => return Err(io::ErrorKind::InvalidInput.into()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
            _ => {}
        }
        for item in fs::read_dir(root)? {
            let path = item?.path();
            if !valid(&path, roots) {
                continue;
            }
            match fs::symlink_metadata(&path) {
                Ok(meta) => items.push(row(path, Some(&meta))?),
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                Err(err) => return Err(err),
            }
        }
    }
    Ok(items)
}

/// List directly, or ask Finder after an explicit user action. A refusal is never an empty list.
pub fn list() -> io::Result<Vec<RecycledItem>> {
    let roots = roots();
    let denied = match direct(&roots) {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied && FINDER.load(Ordering::Acquire) => {
            e
        }
        other => {
            READ_ONLY.store(other.is_err(), Ordering::Release);
            return other;
        }
    };
    READ_ONLY.store(true, Ordering::Release);
    let (mut size, mut ok) = (0, false);
    // SAFETY: the two writable outputs are live until the bridge returns.
    let p = unsafe { arke_finder_trash(&raw mut size, &raw mut ok) };
    // SAFETY: bridge's result comes from copyBytes.
    let data = unsafe { super::bytes(p, size) }.unwrap_or_default();
    if !ok {
        FINDER.store(false, Ordering::Release);
        return Err(denied);
    }
    let mut items = Vec::new();
    for raw in data.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let (&kind, raw) = raw.split_first().ok_or(io::ErrorKind::InvalidData)?;
        let path = PathBuf::from(OsString::from_vec(raw.to_vec()));
        if !valid(&path, &roots) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let meta = fs::symlink_metadata(&path).ok();
        let mut item = row(path, meta.as_ref())?;
        if meta.is_none() {
            item.is_dir = kind == b'd';
        }
        items.push(item);
    }
    Ok(items)
}

/// Revalidate all top-level paths against the accessible Trash before a destructive operation.
pub fn checked(items: &[RecycledItem]) -> io::Result<Vec<PathBuf>> {
    let roots = roots();
    items
        .iter()
        .map(|item| {
            let path = Path::new(&item.now);
            if !valid(path, &roots)
                || !path
                    .parent()
                    .is_some_and(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()))
            {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let meta = fs::symlink_metadata(path)?;
            let current = row(path.to_owned(), Some(&meta))?;
            if current.name != item.name
                || current.from != item.from
                || current.is_dir != item.is_dir
                || current.size != item.size
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Ok(path.to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_listing_tracks_real_changes_and_never_follows_links() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join(".Trash");
        fs::create_dir(&bin).unwrap();
        let roots = [bin.clone()];
        let object = bin.join("test");
        fs::write(&object, b"123").unwrap();
        fs::write(bin.join(".DS_Store"), b"").unwrap();
        let meta = fs::symlink_metadata(&object).unwrap();
        remember(&tmp.path().join("old"), &object, &meta);
        let rows = direct(&roots).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].size, 3);
        assert_eq!(rows[0].name, "old");
        assert_eq!(rows[0].from, tmp.path());
        fs::rename(&object, tmp.path().join("restored")).unwrap();
        assert!(direct(&roots).unwrap().is_empty());
        assert!(!valid(&tmp.path().join("restored"), &roots));
        assert!(!valid(&bin.join("folder/child"), &roots));
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(&bin, &link).unwrap();
        assert!(direct(&[link]).is_err());
    }
}
