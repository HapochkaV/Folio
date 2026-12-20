<p align="center">
  <img src="docs/images/folio/header.svg" width="100%" alt="Folio for macOS">
</p>
<p align="center">
  <strong>A free, open-source dual-pane file manager for macOS.</strong><br>
  Keep two folders side by side, search across a project and collect files for one transfer.
</p>
<p align="center">
  <a href="https://github.com/HapochkaV/Folio/releases/latest"><strong>Download for Apple silicon ↓</strong></a> &nbsp; · &nbsp;
  <a href="#installation">Install</a> &nbsp; · &nbsp;
  <a href="README.ru.md">Русский</a> &nbsp; · &nbsp;
  <a href="#project-and-license">Based on Arke</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/panes-dark.png">
  <img src="docs/images/folio/panes-light.png" width="100%" alt="Folio with nine illustrations in Prints on the left and the Exports folder in list view on the right">
</picture>

## Two folders, one window

I use Folio when I’m putting a project together. I keep **Exports** open on the right and browse the artwork on the left. The source can show big thumbnails while the destination stays a compact list.

- **Pair two tabs.** Drag a folder tab onto the center of another. Drop near an edge to reorder them. Leaving split view restores both tabs.
- **Collect files on the Shelf.** Pick files from several folders, open the destination, then copy or move the whole selection in one go.
- **Save a workspace.** Give a group of tabs a name and reopen it when you return to the project.

## Find the right file

Press <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>F</kbd> to search a folder and its subfolders. Here, typing `poster` finds nine images across three collections. The **Location** column shows where each one lives. Select a result to check the artwork in the preview pane.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/search-dark.png">
  <img src="docs/images/folio/search-light.png" width="100%" alt="Search results for poster in Alpine, Seaside and Celestial, with a preview of Lagoon Poster.png and three items on the Shelf">
</picture>

Search feels fast in my day-to-day work, just as it did in Arke. I haven’t run speed benchmarks against Arke or Finder.

## On the Mac

| Action | How |
| --- | --- |
| Back or forward in the active pane | Swipe right or left with **three fingers**. Two fingers scroll. |
| Focus the search box | <kbd>⌘</kbd> <kbd>F</kbd> |
| Enter a folder path | <kbd>⌘</kbd> <kbd>L</kbd> |
| Check file properties | <kbd>⌘</kbd> <kbd>I</kbd> or right-click → **Properties** |
| Browse apps | Open **Applications** in the sidebar. Double-click an app icon to launch it. |

Folio includes all 15 interface languages from Arke. You can use it alongside Finder without changing how macOS opens folders.

## Installation

1. Download **Folio-0.1.1-macOS-arm64.zip** from the [GitHub release](https://github.com/HapochkaV/Folio/releases/tag/0.1.1).
2. Unzip it and drag **Folio.app** to **Applications**.

The build is for **Apple silicon**. It is ad hoc signed and has not been notarized by Apple. macOS may block the first launch. The release page includes the SHA-256 checksum.

<details>
<summary><strong>Build from source</strong></summary>

The release was built with Xcode 27.2 and Rust 1.100.0 on Apple silicon.

```sh
git clone https://github.com/HapochkaV/Folio.git
cd Folio
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 ./packaging/macos/bundle.sh --release
open target/Folio.app
```

</details>

<details>
<summary><strong>Current limits</strong></summary>

macOS may restrict access to Trash. Folio can request a read-only listing from Finder with your permission. Whole-disk indexing, automatic updates and administrator-assisted app installation are unavailable in this release.

</details>

## Project and license

Folio is a modified version of [Koimsurai/Arke](https://github.com/Koimsurai/Arke/tree/5336b7c2c0c8b4e9ecea9019e949df6c61feb747), based on Arke 0.14.0. Arke © 2026 Koimsurai. Folio is maintained independently by [HapochkaV](https://github.com/HapochkaV) and is not an official Arke release.

Folio is free software under the [GNU AGPL version 3 only](LICENSE), without warranty. See [NOTICE](NOTICE), [third-party notices](THIRD_PARTY_NOTICES.md) and [dependency licenses](THIRD_PARTY_LICENSES.md).
