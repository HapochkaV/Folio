<p align="center">
  <img src="docs/images/folio/header.svg" width="100%" alt="Folio for macOS">
</p>
<p align="center">
  <strong>A free, open-source dual-pane file manager for macOS.</strong><br>
  Keep two folders in view, search across a project and gather files for one transfer.
</p>
<p align="center">
  <a href="https://github.com/HapochkaV/Folio/releases/latest"><strong>Download for Apple silicon ↓</strong></a> &nbsp; · &nbsp;
  <a href="#cloud-accounts">Cloud accounts</a> &nbsp; · &nbsp;
  <a href="#installation">Install</a> &nbsp; · &nbsp;
  <a href="README.ru.md">Русский</a> &nbsp; · &nbsp;
  <a href="#project-and-license">Based on Arke</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/panes-dark.png">
  <img src="docs/images/folio/panes-light.png" width="100%" alt="Folio with nine illustrations in Prints on the left and the Exports folder in list view on the right">
</picture>

## Why Folio?

Say you’re assembling a print order. You need to see which posters you’ve already exported while you pick the next one.

1. **Pair two tabs.** Drag one tab onto the center of another. Keep large thumbnails in **Prints** on the left and a compact list in **Exports** on the right. Drop near an edge to reorder tabs instead.
2. **Gather the files.** Add posters from different folders to the **Shelf**. Add a spreadsheet with the print sizes, then copy or move the whole set together.
3. **Pick up where you left off.** Save the tabs as a workspace. Reopen it tomorrow with the same folders side by side.

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/photos-dark.png">
        <img src="docs/images/folio/photos-light.png" width="100%" alt="Photos view showing a grid of landscape illustrations and a November 2026 date selector">
      </picture>
      <br><strong>Browse by date</strong><br>
      Switch to Photos to see the artwork at its original aspect ratio. Sort by date to jump through the collection on a timeline.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/archive-dark.png">
        <img src="docs/images/folio/archive-light.png" width="100%" alt="Eclipse Proof.png selected and previewed inside Proofs.zip">
      </picture>
      <br><strong>Look inside a ZIP</strong><br>
      Choose <strong>Open as a folder</strong> and select an image to preview it before extracting anything.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/workspaces-dark.png">
        <img src="docs/images/folio/workspaces-light.png" width="100%" alt="Workspaces dialog with three saved projects, including Poster studio with three tabs and four panes">
      </picture>
      <br><strong>Reopen a project</strong><br>
      Save a set of tabs and split panes under one name. Opening a workspace replaces unpinned tabs and keeps pinned tabs open.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/layout-dark.png">
        <img src="docs/images/folio/layout-light.png" width="100%" alt="Edit layout showing three tab positions and a drop target for hiding buttons">
      </picture>
      <br><strong>Put tabs where you want them</strong><br>
      Choose the sidebar, title bar or a separate row. Drag toolbar buttons to rearrange them or hide the ones you rarely use.
    </td>
  </tr>
</table>

## Cloud accounts

Open **Google Drive** in one pane and a folder on your Mac in the other. Copy files in either direction. Only the services you connect appear in the sidebar.

1. Open **Settings → Sidebar and Home → Cloud accounts**.
2. Click **Connect** beside **Google Drive**, **OneDrive** or **Dropbox**. Choose your account in the browser and review the permissions requested by [rclone](https://rclone.org/). For **iCloud Drive**, enable it in macOS first, then click **Connect** in Folio.
3. Open the connected service under **Mac**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/cloud-drive-dark.png">
  <img src="docs/images/folio/cloud-drive-light.png" width="100%" alt="Google Drive marked Connected in Settings and listed under Mac in the sidebar">
</picture>

<details>
<summary>See the available services before connecting</summary>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/cloud-start-dark.png">
  <img src="docs/images/folio/cloud-start-light.png" width="100%" alt="Cloud accounts in Folio with Connect buttons for iCloud Drive, Google Drive, OneDrive and Dropbox">
</picture>

</details>

**Upgrading from 0.1.3?** If you added a sync folder, click **Disconnect** beside that shortcut, then **Connect** to sign in. Your files stay in place. [Account permissions and transfer limits](docs/CLOUD.md)

## Search across a project

Press <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>F</kbd> to search a folder and its subfolders. Here, `poster` finds nine images across three collections. The **Location** column tells you which folder each came from. Select a result to check the artwork while the list stays in view.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/folio/search-dark.png">
  <img src="docs/images/folio/search-light.png" width="100%" alt="Search results for poster in Alpine, Seaside and Celestial, with a preview of Lagoon Poster.png and three items on the Shelf">
</picture>

Try `poster type:image size:<1mb dm:2026` to find images with “poster” in the name, under 1 MB and modified in 2026. Remove any filter to widen the search.

Search feels fast to me, just as it did in Arke. I haven’t benchmarked it against Arke or Finder.

## Folio and Finder

Use Folio alongside Finder. Installing it leaves your default folder settings alone.

| Task | Folio | Finder |
| --- | --- | --- |
| Keep two folders in view | Pair two tabs in one window and choose a view for each pane. | Arrange two [Finder windows](https://support.apple.com/en-mo/guide/mac-help/mchlp1032/mac) side by side. |
| Check a ZIP | Browse the archive and preview an image inside it. | Double-click the ZIP to [expand it](https://support.apple.com/en-euro/guide/mac-help/mchlp2528/27/mac/27) with the default setup. |
| Rename a batch | Give three PNGs one name to get `Coast (1).png`, `Coast (2).png` and `Coast (3).png`. | [Rename multiple items](https://support.apple.com/guide/mac-help/mchlp1144/mac) to replace part of a name, add text or choose a numbering format. |

<details>
<summary><strong>Mac shortcuts, gestures and apps</strong></summary>

| Action | How |
| --- | --- |
| Back or forward in the active pane | Swipe **three fingers** left to go back or right to go forward. Two fingers scroll. |
| Focus the search box | <kbd>⌘</kbd> <kbd>F</kbd> |
| Enter a folder path | <kbd>⌘</kbd> <kbd>L</kbd> |
| Check file properties | <kbd>⌘</kbd> <kbd>I</kbd> or right-click → **Properties** |
| Browse apps | Open **Applications** in the sidebar. Double-click an app icon to launch it. |

</details>

<details>
<summary><strong>15 interface languages</strong></summary>

English · Deutsch · Español · Français · Italiano · Polski · Português (Brasil) · Русский · Українська · Tiếng Việt · ภาษาไทย · 한국어 · 日本語 · 简体中文 · 繁體中文

</details>

## Dates and updates

- In **Settings → Browsing → Date format**, choose short dates such as `Today 12:44`, `Yesterday 19:30` and `15.03.26`, or full timestamps such as `15.03.2026 19:30`.
- In **About Folio**, check GitHub for a stable update. Folio verifies the ZIP against GitHub’s SHA-256. Select **Show in folder**, quit Folio, unzip the archive and replace Folio.app in Applications. If you’re on 0.1.2, install the update manually.

[Release history](CHANGELOG.md) · [Report a problem or suggest an idea](https://github.com/HapochkaV/Folio/issues/new/choose) · [Adaptations from Arke](docs/UPSTREAM_SYNC.md)

## Installation

1. Download **Folio-0.1.4-macOS-arm64.zip** from the [GitHub release](https://github.com/HapochkaV/Folio/releases/tag/0.1.4).
2. Unzip it and drag **Folio.app** to **Applications**.
3. On a Mac with **Apple silicon**, open **Folio.app** from **Applications**.

### If Apple can’t verify Folio

Folio 0.1.4 has an ad hoc signature and hasn’t been notarized by Apple. These steps apply only if macOS says Apple can’t verify that Folio is free of malware.

**Stop if macOS says the app is damaged or will harm your Mac.** [Apple explains the different warnings](https://support.apple.com/en-us/102445).

1. Click **Done**. Continue only if you trust the source and the ZIP’s SHA-256 matches the one on the release page.
2. Open **Apple menu → System Settings → Privacy & Security**. Scroll down to **Security** and find **Folio.app**.
3. Click **Open Anyway** next to Folio. Confirm **Open** and authenticate if prompted. The exception applies only to Folio.

**No button?** Try opening Folio from **Applications** again, then return to **Privacy & Security**. [Apple says the button is available for about an hour](https://support.apple.com/en-us/guide/mac-help/mh40616/mac) after a launch attempt.

<details>
<summary><strong>How to check the ZIP in Terminal</strong></summary>

For the original filename in Downloads, run the command below. Compare the full result with the [release checksum](https://github.com/HapochkaV/Folio/releases/tag/0.1.4).

```sh
shasum -a 256 "$HOME/Downloads/Folio-0.1.4-macOS-arm64.zip"
```

</details>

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

Folio brings [Koimsurai/Arke](https://github.com/Koimsurai/Arke/tree/5336b7c2c0c8b4e9ecea9019e949df6c61feb747) 0.14.0 to macOS. Arke © 2026 Koimsurai. The original Rust and GPUI project provides the file browser, search, Shelf and workspaces.

[HapochkaV](https://github.com/HapochkaV) maintains this independent port. The Mac changes include three-finger history navigation, application icons and the ability to pair two existing tabs by dragging one onto the other. Folio is not an official Arke release.

Folio is free software under the [GNU AGPL version 3 only](LICENSE), without warranty. See [NOTICE](NOTICE), [third-party notices](THIRD_PARTY_NOTICES.md) and [dependency licenses](THIRD_PARTY_LICENSES.md).
