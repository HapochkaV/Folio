//! Darwin's mount table without blocking on disconnected network shares.
use std::ffi::{CString, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// Paths of mounted volumes and whether they are remote.
pub fn mounts() -> Vec<(PathBuf, bool)> {
    // SAFETY: null with size zero requests only the count.
    let n = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    if n < 0 {
        return vec![];
    }
    let mut rows = Vec::<libc::statfs>::with_capacity(n as usize + 8);
    let Ok(size) = i32::try_from(rows.capacity() * size_of::<libc::statfs>()) else {
        return vec![];
    };
    // SAFETY: the allocation holds size bytes and is not accessed until getfsstat returns.
    let filled = unsafe { libc::getfsstat(rows.as_mut_ptr(), size, libc::MNT_NOWAIT) };
    if filled < 0 || filled as usize > rows.capacity() {
        return vec![];
    }
    // SAFETY: the kernel initialized exactly filled records.
    unsafe { rows.set_len(filled as usize) };
    rows.iter()
        .map(|row| {
            let bytes: Vec<_> = row
                .f_mntonname
                .iter()
                .take_while(|b| **b != 0)
                .map(|b| *b as u8)
                .collect();
            (
                PathBuf::from(OsStr::from_bytes(&bytes)),
                row.f_flags & libc::MNT_LOCAL as u32 == 0,
            )
        })
        .collect()
}
/// The root filesystem and volumes normally visible to Finder.
pub fn visible() -> Vec<(PathBuf, bool)> {
    mounts()
        .into_iter()
        .filter(|(p, _)| p == Path::new("/") || p.parent() == Some(Path::new("/Volumes")))
        .collect()
}
/// The closest containing mount and whether it is remote.
pub fn volume(path: &Path) -> Option<(PathBuf, bool)> {
    mounts()
        .into_iter()
        .filter(|(p, _)| path.starts_with(p))
        .max_by_key(|(p, _)| p.as_os_str().len())
}
/// Available and total bytes.
pub fn space(path: &Path) -> Option<(u64, u64)> {
    let name = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: name is terminated and stat points to a full writable record.
    if unsafe { libc::statfs(name.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: statfs succeeded.
    let stat = unsafe { stat.assume_init() };
    let block = u64::from(stat.f_bsize);
    Some((
        stat.f_bavail.saturating_mul(block),
        stat.f_blocks.saturating_mul(block),
    ))
}
