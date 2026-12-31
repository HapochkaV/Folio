# Changelog · Folio for macOS

## 0.1.3 (2026-12-31)

### Added

- Choose synced iCloud Drive, Google Drive, OneDrive or Dropbox folders in Sidebar and Home. Each shortcut opens in either pane. Sync and sign-in stay with the provider.
- Check stable GitHub releases in About and download a SHA-256-verified ZIP for your Mac. Finish the replacement in Finder. About also links to stars and feedback.

### Fixed

- Short dates use local calendar days for Today and Yesterday, followed by the 24-hour time. Older dates use DD.MM.YY. Full mode keeps DD.MM.YYYY HH:mm.
- Reopen all closed tabs in this window, browse branches beyond 500 folders, and refresh sidebar names after a language change. Adapted from Arke 0.15.1 and 0.15.2.
- Clarified the English Finder permission request for reading Trash contents.

## 0.1.2 (2026-12-21)

### Added

- Drag one or more local files from Folio into Finder, the desktop or an app that accepts file URLs. Hold Option to request a copy. The destination performs the transfer.
- Use Command to toggle items with a selection rectangle. Drag the separator under the top sidebar tabs to change their height.

### Fixed

- Swipe left with three fingers to go back and right to go forward in the active pane.
- Kept multi-selection on hover and pinned Home tabs in place. Folder menus now open new tabs in the background.
- Improved navigation in the path bar, preview resizing, pinch zoom and the selection after deleting a previewed file.
- Reduced work on the UI thread during large file operations. Permanent deletion counts nested entries and Trash refreshes during loading.
- Grouped files by their default application when opening search results. Standard user folders use system locations.
- Improved keyboard focus and text input, archive file names, WebDAV redirects and FTP compatibility.
- Adapted selected fixes from Koimsurai/Arke 0.14.1. See docs/UPSTREAM_SYNC.md for the complete comparison.

## 0.1.1 (2026-12-20)

### Fixed

- Restored file menus and settings popups, added side-by-side tabs and three-finger navigation, and included the year in dates.
