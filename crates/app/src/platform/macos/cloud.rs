//! Only selected cloud accounts are listed. Keep existing local shortcuts until explicitly removed.
use crate::settings::Settings;
use crate::shell::{Place, PlaceKind};
use std::path::PathBuf;

pub(crate) const PROVIDERS: [(&str, &str, &str); 4] = [
    ("iCloud Drive", "pick-icloud", "remove-icloud"),
    ("Google Drive", "pick-google", "remove-google"),
    ("OneDrive", "pick-onedrive", "remove-onedrive"),
    ("Dropbox", "pick-dropbox", "remove-dropbox"),
];

pub(crate) fn icloud() -> Option<PathBuf> {
    let root = arke_platform::paths::home().join("Library/Mobile Documents/com~apple~CloudDocs");
    root.is_dir().then_some(root)
}

pub(crate) fn account(label: &str, path: &std::path::Path) -> Option<arke_core::remote::RemoteUrl> {
    arke_core::remote::RemoteUrl::from_path(path)
        .filter(|url| url.is_root() && arke_remote::cloud::provider(url) == Some(label))
}

pub(crate) fn append_places(places: &mut Vec<Place>, settings: &Settings) {
    for (label, _, _) in PROVIDERS {
        if let Some(path) = settings.cloud_folders.get(label)
            && (path.is_absolute() || account(label, path).is_some())
            && !places.iter().any(|p| p.path == *path)
        {
            places.push(Place {
                label: label.into(),
                path: path.clone(),
                kind: PlaceKind::Cloud,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_cloud_opt_in_survives_restart_and_deduplicates() {
        let mut s = Settings::default();
        let mut places = Vec::new();
        append_places(&mut places, &s);
        assert!(places.is_empty());
        for (label, _, _) in PROVIDERS {
            s.cloud_folders
                .insert(label.into(), PathBuf::from("/Cloud").join(label));
        }
        s.cloud_folders.insert(
            "Google Drive".into(),
            "cloud://drive-0123456789abcdef".into(),
        );
        let restored = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        append_places(&mut places, &restored);
        append_places(&mut places, &restored);
        assert_eq!(places.len(), 4);
        assert!(arke_core::site::off_disk(&places[1].path));
        assert!(places.iter().all(|p| p.kind == PlaceKind::Cloud));
    }
}
