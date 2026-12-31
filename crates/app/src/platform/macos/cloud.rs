//! User-selected File Provider locations. Sync and authentication stay with macOS and the provider.
use crate::settings::Settings;
use crate::shell::{Place, PlaceKind};
use std::path::PathBuf;

pub(crate) const PROVIDERS: [(&str, &str, &str); 4] = [
    ("iCloud Drive", "pick-icloud", "remove-icloud"),
    ("Google Drive", "pick-google", "remove-google"),
    ("OneDrive", "pick-onedrive", "remove-onedrive"),
    ("Dropbox", "pick-dropbox", "remove-dropbox"),
];

pub(crate) fn start_folder(provider: &str) -> Option<PathBuf> {
    let home = arke_platform::paths::home();
    if provider == "iCloud Drive" {
        let root = home.join("Library/Mobile Documents/com~apple~CloudDocs");
        return root.is_dir().then_some(root);
    }
    let root = home.join("Library/CloudStorage");
    let prefix = provider.replace(' ', "").to_lowercase();
    let mut roots = std::fs::read_dir(&root).ok()?.flatten().filter(|e| {
        e.file_name()
            .to_string_lossy()
            .replace(' ', "")
            .to_lowercase()
            .starts_with(&prefix)
            && e.path().is_dir()
    });
    // Never guess which account the user wants.
    match (roots.next(), roots.next()) {
        (Some(entry), None) => Some(entry.path()),
        _ => Some(root),
    }
}

pub(crate) fn append_places(places: &mut Vec<Place>, settings: &Settings) {
    for (label, _, _) in PROVIDERS {
        if let Some(path) = settings.cloud_folders.get(label)
            && path.is_absolute()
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
        let restored = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        append_places(&mut places, &restored);
        append_places(&mut places, &restored);
        assert_eq!(places.len(), 4);
        assert!(places.iter().all(|p| p.kind == PlaceKind::Cloud));
    }
}
