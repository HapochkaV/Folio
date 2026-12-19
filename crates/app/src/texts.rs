//! Texts built into the exe compressed (`build.rs`): the interface texts of `locales/*.yml`, the
//! changelogs and the license texts. Each is unpacked when something first asks for it.
//!
//! The interface texts are one block per language plus one for the keys, which the languages
//! share. Only the languages used are unpacked: the one shown, and English for a text it doesn't
//! have. `rust_i18n::i18n!` would keep every language uncompressed in the exe and load all of them
//! into memory at the first text.

use std::borrow::Cow;
use std::io::Read as _;
use std::sync::OnceLock;

/// Looked up for every text drawn, with keys of Arke's own: a fast hash will do.
type HashMap<K, V> = std::collections::HashMap<K, V, foldhash::fast::RandomState>;

/// `(language, its texts packed)`, in the order of [`TABLES`].
const LANGUAGES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/languages.rs"));
const KEYS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/keys.z"));

/// What stands for a text a language doesn't have.
const NONE: &str = "\u{1}";

/// The languages Arke has texts in (`en`, `zh-TW`...): those of `locales/*.yml`, which are the
/// languages of `arke_lang` (a test checks it).
#[cfg_attr(
    not(target_os = "linux"),
    expect(
        dead_code,
        reason = "only the Linux desktop entry lists every language"
    )
)]
pub(crate) fn locales() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|(name, _)| *name)
}

/// The text `packed` holds.
pub(crate) fn unpack(packed: &[u8]) -> String {
    let mut text = String::new();
    if let Err(err) = flate2::read::ZlibDecoder::new(packed).read_to_string(&mut text) {
        // Packed by this build and part of the exe: only a damaged exe gets here.
        log::error!("a text built into Arke can't be unpacked: {err}");
    }
    text
}

/// `packed`'s NUL-separated texts. They are used for as long as Arke runs.
fn table(packed: &[u8]) -> Vec<&'static str> {
    let text: &'static str = Box::leak(unpack(packed).into_boxed_str());
    text.split('\0').collect()
}

/// Each key's place in the languages' tables.
fn places() -> &'static HashMap<&'static str, usize> {
    static PLACES: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    PLACES.get_or_init(|| table(KEYS).into_iter().zip(0..).collect())
}

/// What a key ends in when its text is the Linux wording of the key without it. Linux desktops
/// call the Recycle Bin the Trash, so `recycle.title_trash` holds what `recycle.title` says
/// there (`locales/trash.yml`). The call sites ask for the plain key on both systems.
const LINUX_SUFFIX: &str = "_trash";

/// For each key that has a Linux wording, the place of the key that holds it.
fn linux_places() -> &'static HashMap<usize, usize> {
    static LINUX: OnceLock<HashMap<usize, usize>> = OnceLock::new();
    LINUX.get_or_init(|| {
        let places = places();
        places
            .iter()
            .filter_map(|(key, at)| Some((*places.get(key.strip_suffix(LINUX_SUFFIX)?)?, *at)))
            .collect()
    })
}

/// The text at `at` in `texts` as this system shows it: the Linux wording on Linux when the
/// language has one, otherwise the text itself. `None` for a text the language doesn't have.
fn shown(texts: &[&'static str], at: usize) -> Option<&'static str> {
    let has = |at: usize| texts.get(at).copied().filter(|text| *text != NONE);
    if cfg!(any(target_os = "linux", target_os = "macos"))
        && let Some(text) = linux_places().get(&at).and_then(|at| has(*at))
    {
        return Some(text);
    }
    has(at)
}

/// The texts of `locale`; `None` for a language Arke doesn't have.
fn language(locale: &str) -> Option<&'static [&'static str]> {
    static TABLES: [OnceLock<Vec<&'static str>>; LANGUAGES.len()] =
        [const { OnceLock::new() }; LANGUAGES.len()];
    let at = LANGUAGES.iter().position(|(name, _)| *name == locale)?;
    Some(TABLES[at].get_or_init(|| {
        let texts = table(LANGUAGES[at].1);
        #[cfg(target_os = "macos")]
        let texts = mac_texts(texts);
        texts
    }))
}

/// Keep the upstream catalogs intact. Only product labels are adapted on macOS.
/// Project names in attribution, URLs and the changelog remain unchanged.
#[cfg(target_os = "macos")]
fn mac_texts(mut texts: Vec<&'static str>) -> Vec<&'static str> {
    for (&key, &at) in places() {
        let text = texts[at];
        if let Some(copy) = mac_label(key, text) {
            texts[at] = Box::leak(copy.into_boxed_str());
        }
    }
    for (key, alt) in [
        ("settings.about", "mac.about"),
        ("settings.swipe_nav", "mac.swipe_title"),
        ("settings.swipe_nav_desc", "mac.swipe_desc"),
        ("settings.reset_all_message", "mac.reset"),
    ] {
        texts[places()[key]] = texts[places()[alt]];
    }
    texts
}

#[cfg(target_os = "macos")]
fn mac_label(key: &str, text: &str) -> Option<String> {
    match key {
        "sidebar.this_pc" | "scope.computer" => Some("Mac".into()),
        "accent.arke" => Some("Folio".into()),
        "settings.about_legal" => Some(
            text.replace("Arke", "Folio")
                .replace("AGPL-3.0", "AGPL-3.0-only"),
        ),
        "settings.size_units_binary" => Some("1 KB = 1024 B".into()),
        "settings.theme_desc" | "settings.accent_windows" => Some(text.replace("Windows", "macOS")),
        "settings.font_sample"
        | "settings.background_hint"
        | "settings.version"
        | "menu.set_background"
        | "menu.import_settings"
        | "tray.quit"
        | "net.key_changed_body"
        | "redirect.body"
        | "redirect.sign_in_body"
        | "ops.crashed"
        | "error.opens_with_arke"
        | "clip.remote_too_large"
        | "cmd.global_search" => Some(text.replace("Arke", "Folio")),
        _ if key.starts_with("backup.") && text.contains("Arke") => {
            Some(text.replace("Arke", "Folio"))
        }
        _ => None,
    }
}

/// The interface texts, for `t!`.
pub(crate) struct Packed;

impl rust_i18n::Backend for Packed {
    fn available_locales(&self) -> Vec<Cow<'_, str>> {
        LANGUAGES
            .iter()
            .map(|(name, _)| Cow::Borrowed(*name))
            .collect()
    }

    fn translate(&self, locale: &str, key: &str) -> Option<Cow<'_, str>> {
        let texts = language(locale)?;
        shown(texts, *places().get(key)?).map(Cow::Borrowed)
    }

    /// Every text but the Linux wordings, which show in place of the keys they belong to.
    fn messages_for_locale(&self, locale: &str) -> Option<Vec<(Cow<'_, str>, Cow<'_, str>)>> {
        let texts = language(locale)?;
        Some(
            places()
                .iter()
                .filter(|(key, _)| !key.ends_with(LINUX_SUFFIX))
                .filter_map(|(key, at)| Some((*key, shown(texts, *at)?)))
                .map(|(key, text)| (Cow::Borrowed(key), Cow::Borrowed(text)))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use rust_i18n::Backend as _;

    use super::*;

    /// Every text of `locales/*.yml` comes out as written there, in every language; on Linux a
    /// text that has a Linux wording comes out as that.
    #[test]
    fn every_text_comes_out_as_written() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/locales");
        let written = rust_i18n_support::load_locales(dir, |_| false);
        // The files have the languages of the list, no more and no fewer (`arke_lang::LANGS`).
        let mut files: Vec<&str> = written.keys().map(String::as_str).collect();
        files.sort_unstable();
        let mut listed: Vec<&str> = arke_lang::codes().collect();
        listed.sort_unstable();
        assert_eq!(
            files, listed,
            "the locale files and the language list differ"
        );
        assert_eq!(Packed.available_locales().len(), written.len());
        for (locale, texts) in written {
            assert!(texts.len() > 1000, "{locale} has {} texts", texts.len());
            for &key in places().keys().filter(|k| k.starts_with("mac.")) {
                assert!(
                    texts.get(key).is_some_and(|s| !s.trim().is_empty()),
                    "{locale} {key}"
                );
            }
            let mut linux_wordings = 0;
            for (key, text) in &texts {
                let linux = texts.get(&format!("{key}{LINUX_SUFFIX}"));
                linux_wordings += usize::from(linux.is_some());
                let expected = if cfg!(any(target_os = "linux", target_os = "macos")) {
                    linux.unwrap_or(text)
                } else {
                    text
                };
                #[cfg(target_os = "macos")]
                let expected = match key.as_str() {
                    "settings.about" => texts["mac.about"].clone(),
                    "settings.swipe_nav" => texts["mac.swipe_title"].clone(),
                    "settings.swipe_nav_desc" => texts["mac.swipe_desc"].clone(),
                    "settings.reset_all_message" => texts["mac.reset"].clone(),
                    _ => super::mac_label(key, expected).unwrap_or_else(|| expected.clone()),
                };
                assert_eq!(
                    Packed.translate(&locale, key).as_deref(),
                    Some(expected.as_str()),
                    "{locale} {key}"
                );
            }
            assert!(linux_wordings > 0, "{locale} has no Linux wordings");
            let all = Packed.messages_for_locale(&locale).unwrap();
            assert_eq!(all.len(), texts.len() - linux_wordings, "{locale}");
        }
        assert_eq!(Packed.translate("en", "no.such.key"), None);
        assert_eq!(Packed.translate("xx", "conflict.go"), None);
    }

    /// A Linux wording stands for a key that exists and keeps its `%{placeholders}`, or the text
    /// would lose a name or a count.
    #[test]
    fn a_linux_wording_keeps_the_placeholders_of_its_key() {
        fn placeholders(text: &str) -> Vec<&str> {
            let mut found: Vec<&str> = text
                .split("%{")
                .skip(1)
                .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
                .collect();
            found.sort_unstable();
            found
        }
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/locales");
        for (locale, texts) in rust_i18n_support::load_locales(dir, |_| false) {
            for (key, text) in &texts {
                let Some(base) = key.strip_suffix(LINUX_SUFFIX) else {
                    continue;
                };
                let base_text = texts
                    .get(base)
                    .unwrap_or_else(|| panic!("{locale} {key} has no {base}"));
                assert_eq!(
                    placeholders(text),
                    placeholders(base_text),
                    "{locale} {key}"
                );
            }
        }
    }
}
