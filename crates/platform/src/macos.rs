//! AppKit, Foundation, Keychain and Darwin services used by Arke.
use crate::types::{PdfRender, PickRequest};
use arke_core::remote::RemoteUrl;
use arke_core::thumbs::Thumbnail;
use arke_remote::creds::{SecretStore, target_name};
use security_framework::passwords;
use std::ffi::{CStr, CString, OsString, c_char};
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
pub mod bin;
pub mod volumes;

unsafe extern "C" {
    fn folio_quarantine(path: *const c_char, source: *const c_char) -> bool;
    fn folio_user_folder(name: *const c_char) -> *mut c_char;
    fn folio_application_path(path: *const c_char) -> *mut c_char;
    fn folio_default_app(path: *const c_char) -> *mut c_char;
    fn folio_enable_swipes(view: *mut std::ffi::c_void);
    fn folio_watch_swipes(send: extern "C" fn(isize, bool));
    fn arke_trash(path: *const c_char, message: *mut *mut c_char) -> *mut c_char;
    fn arke_locale(language: bool) -> *mut c_char;
    fn arke_click_time() -> f64;
    fn arke_pick(
        title: *const c_char,
        folder: *const c_char,
        patterns: *const c_char,
    ) -> *mut c_char;
    fn arke_sequence() -> u32;
    fn arke_has_files() -> bool;
    fn arke_write(
        paths: *const *const c_char,
        count: usize,
        text: *const c_char,
        sequence: *mut u32,
    ) -> bool;
    fn arke_clear(sequence: u32);
    fn arke_files(size: *mut usize, sequence: *mut u32) -> *mut u8;
    fn arke_bitmap(
        path: *const c_char,
        page: u32,
        width: u32,
        height: u32,
        pages: *mut u32,
        size: *mut usize,
    ) -> *mut u8;
}

fn name(path: &Path) -> io::Result<CString> {
    Ok(CString::new(path.as_os_str().as_bytes())?)
}

// SAFETY: callers must pass null or a freshly strdup'd string from bridge.m.
unsafe fn owned(p: *mut c_char) -> Option<OsString> {
    if p.is_null() {
        return None;
    }
    // SAFETY: p is a live NUL-terminated allocation until the free below.
    let bytes = unsafe { CStr::from_ptr(p) }.to_bytes().to_vec();
    // SAFETY: sole owner of this strdup result.
    unsafe { libc::free(p.cast()) };
    Some(OsString::from_vec(bytes))
}

// SAFETY: a non-null p must be a fresh malloc buffer of size bytes from bridge.m.
unsafe fn bytes(p: *mut u8, size: usize) -> Option<Vec<u8>> {
    if p.is_null() {
        return None;
    }
    // SAFETY: copyBytes initializes the full buffer before returning it.
    let result = unsafe { std::slice::from_raw_parts(p, size) }.to_vec();
    // SAFETY: sole owner of this allocation.
    unsafe { libc::free(p.cast()) };
    Some(result)
}

/// Move to the system Trash. Never fall back to permanent removal.
pub(crate) fn trash(path: &Path) -> io::Result<PathBuf> {
    let original = path;
    let meta = std::fs::symlink_metadata(path)?;
    let path = name(path)?;
    let mut error = null_mut();
    // SAFETY: path is terminated and error writable until return.
    let dest = unsafe { arke_trash(path.as_ptr(), &raw mut error) };
    // SAFETY: both results are null or independently allocated by bridge.m.
    let message = unsafe { owned(error) };
    // SAFETY: dest is the other owned result of arke_trash.
    let now = unsafe { owned(dest) }.map(PathBuf::from).ok_or_else(|| {
        io::Error::other(message.unwrap_or_default().to_string_lossy().into_owned())
    })?;
    bin::remember(original, &now, &meta);
    Ok(now)
}

/// Preferred display language or regional locale.
pub fn locale(language: bool) -> String {
    // SAFETY: no borrowed input.
    let raw = unsafe { arke_locale(language) };
    // SAFETY: arke_locale returns a strdup result or null.
    unsafe { owned(raw) }
        .unwrap_or_default()
        .to_string_lossy()
        .replace('_', "-")
}
/// The user's double-click interval.
pub fn double_click_time() -> std::time::Duration {
    // SAFETY: reads an AppKit preference, no borrowed input.
    std::time::Duration::from_secs_f64(unsafe { arke_click_time() })
}
/// Show a single-file Open panel on the main thread.
pub fn pick(request: &PickRequest) -> io::Result<Option<PathBuf>> {
    let folder = request.folder.as_deref().map(name).transpose()?;
    let title = CString::new(request.title.as_bytes())?;
    let patterns = CString::new(request.patterns.as_bytes())?;
    // SAFETY: the call is synchronous, all strings remain live.
    let raw = unsafe {
        arke_pick(
            title.as_ptr(),
            folder.as_ref().map_or(null(), |f| f.as_ptr()),
            patterns.as_ptr(),
        )
    };
    // SAFETY: result is null on cancel, otherwise strdup'd.
    Ok(unsafe { owned(raw) }.map(PathBuf::from))
}
/// Ask for a single folder, using the File Provider locations in the native sidebar.
pub fn pick_folder(title: &str, start: Option<&Path>) -> io::Result<Option<PathBuf>> {
    let folder = start.map(name).transpose()?;
    let title = CString::new(title)?;
    // SAFETY: strings live through the synchronous panel. Null patterns select directory mode.
    let result = unsafe {
        arke_pick(
            title.as_ptr(),
            folder.as_ref().map_or(null(), |f| f.as_ptr()),
            null(),
        )
    };
    // SAFETY: null on cancel or an owned strdup buffer.
    Ok(unsafe { owned(result) }.map(PathBuf::from))
}
/// Preserve Gatekeeper checks for a release downloaded by the built-in client.
pub fn quarantine_download(path: &Path, source: &str) -> io::Result<()> {
    let path = name(path)?;
    let source = CString::new(source)?;
    // SAFETY: strings live through the synchronous call.
    if unsafe { folio_quarantine(path.as_ptr(), source.as_ptr()) } {
        Ok(())
    } else {
        Err(io::Error::other("macOS quarantine"))
    }
}
/// Pasteboard generation, also used to scope Arke's Cut operation.
pub fn sequence() -> u32 {
    // SAFETY: no arguments, returns a scalar.
    unsafe { arke_sequence() }
}
/// Test for file URLs without loading the files.
pub fn has_files() -> bool {
    // SAFETY: no arguments, returns a scalar.
    unsafe { arke_has_files() }
}
/// Publish file URLs or plain text.
pub fn write(paths: &[PathBuf], text: Option<&str>) -> io::Result<u32> {
    let names = paths
        .iter()
        .map(|p| name(p))
        .collect::<io::Result<Vec<_>>>()?;
    let pointers: Vec<_> = names.iter().map(|n| n.as_ptr()).collect();
    let text = text.map(CString::new).transpose()?;
    let mut seq = 0;
    // SAFETY: the pointer array and strings remain live for this synchronous call.
    if unsafe {
        arke_write(
            pointers.as_ptr(),
            pointers.len(),
            text.as_ref().map_or(null(), |t| t.as_ptr()),
            &raw mut seq,
        )
    } {
        Ok(seq)
    } else {
        Err(io::Error::other("NSPasteboard write failed"))
    }
}
/// Clear only the pasteboard generation used for this move.
pub fn clear(seq: u32) {
    // SAFETY: no borrowed data.
    unsafe { arke_clear(seq) }
}
/// Read local file URLs atomically with their change count.
pub fn files() -> Option<(Vec<PathBuf>, u32)> {
    let (mut size, mut seq) = (0, 0);
    // SAFETY: both output pointers are valid throughout the call.
    let raw = unsafe { arke_files(&raw mut size, &raw mut seq) };
    // SAFETY: bridge returns copyBytes with its size.
    let data = unsafe { bytes(raw, size) }?;
    Some((
        data.split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(OsString::from_vec(p.to_vec())))
            .collect(),
        seq,
    ))
}
/// Render a page (zero-based), or the file's Finder icon when page is absent.
pub fn bitmap(path: &Path, page: Option<u32>, max: (u32, u32)) -> io::Result<PdfRender> {
    let path = name(path)?;
    let (mut size, mut pages) = (0, 0);
    let w = max.0.clamp(1, 4096);
    let h = max.1.clamp(1, 4096);
    // SAFETY: path is terminated, output pointers are writable or optional null.
    let raw = unsafe {
        arke_bitmap(
            path.as_ptr(),
            page.unwrap_or_default(),
            w,
            h,
            if page.is_some() {
                &raw mut pages
            } else {
                null_mut()
            },
            &raw mut size,
        )
    };
    // SAFETY: bridge returns copyBytes with its size.
    let data = unsafe { bytes(raw, size) }
        .ok_or_else(|| io::Error::other("No image returned by AppKit"))?;
    let image = image::load_from_memory_with_format(&data, image::ImageFormat::Png)
        .map_err(io::Error::other)?
        .into_rgba8();
    Ok(PdfRender {
        pages,
        image: Thumbnail {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        },
    })
}

/// Generic passwords keyed by Arke's protocol, user, host and port identity.
#[derive(Default)]
pub struct Keychain;
const SERVICE: &str = "io.github.koimsurai.Arke.remote";
impl SecretStore for Keychain {
    fn load(&self, url: &RemoteUrl) -> Option<String> {
        String::from_utf8(passwords::get_generic_password(SERVICE, &target_name(url)).ok()?).ok()
    }
    fn save(&self, url: &RemoteUrl, secret: &str) {
        if let Err(e) =
            passwords::set_generic_password(SERVICE, &target_name(url), secret.as_bytes())
        {
            log::warn!("Keychain save: {e}");
        }
    }
    fn forget(&self, url: &RemoteUrl) {
        if let Err(e) = passwords::delete_generic_password(SERVICE, &target_name(url)) {
            log::warn!("Keychain delete: {e}");
        }
    }
}

/// Resolve the first preferred language to one of Arke's translations.
pub fn system_display_locale() -> Option<&'static str> {
    crate::locale::display_locale_for(&locale(true))
}

/// A local application bundle. Keep archive and remote folders inside Arke.
pub fn is_bundle(path: &Path) -> bool {
    path.is_absolute()
        && !arke_core::site::off_disk(path)
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
}

/// Resolve a standard user location without creating it.
pub fn user_folder(folder: &str) -> Option<PathBuf> {
    let folder = CString::new(folder).ok()?;
    // SAFETY: the string lives through the call. The bridge returns null or strdup.
    unsafe { owned(folio_user_folder(folder.as_ptr())) }.map(PathBuf::from)
}

/// Use the bundle path as a grouping key. Display names need not be unique.
pub fn application_path(path: &Path) -> Option<PathBuf> {
    let path = name(path).ok()?;
    // SAFETY: the path lives through the call. The bridge returns null or strdup.
    unsafe { owned(folio_application_path(path.as_ptr())) }.map(PathBuf::from)
}

/// Localized display name of the associated application, read without launching it.
pub fn default_application(path: &Path) -> Option<String> {
    let path = name(path).ok()?;
    // SAFETY: the path lives through the call and the bridge returns null or strdup.
    unsafe { owned(folio_default_app(path.as_ptr())) }?
        .into_string()
        .ok()
}

/// Install once on the AppKit main thread. Events stay within the application.
pub fn watch_swipes(send: extern "C" fn(isize, bool)) {
    // SAFETY: the callback is a static function with the same ABI as the monitor.
    unsafe { folio_watch_swipes(send) }
}

/// Enable indirect touch delivery for a Folio workspace.
///
/// # Safety
/// `view` must point to the workspace's live NSView on the AppKit main thread.
pub unsafe fn enable_swipes(view: *mut std::ffi::c_void) {
    // SAFETY: the caller borrows a live view for the duration of this call.
    unsafe { folio_enable_swipes(view) }
}
