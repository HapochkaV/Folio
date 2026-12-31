# Cloud accounts in Folio 0.1.4

Use **Settings → Sidebar and Home → Cloud accounts**. Choose **Connect** for Google Drive, OneDrive or Dropbox. Folio uses the browser and [rclone](https://rclone.org/) to request read and write access. Check the account and permissions on the provider’s consent screen. Select Cancel in Folio to stop waiting for an unfinished browser login. Folio adds a location under **Mac** only after it can list the remote root. iCloud Drive uses the system account and must be enabled on this Mac.

Each connected provider can be opened in either pane. Opening and previewing downloads a copy. Editing a downloaded copy does not upload it automatically. Upload by copying to the cloud pane. Uploads are staged in a temporary file, so the Mac needs enough free space. Folder deletion is limited to empty folders. Disconnecting locally leaves remote files in place and removes the encrypted configuration and its Keychain key. Revoke rclone separately at the provider if necessary. Downloaded previews may remain in the cache.

A 0.1.3 local shortcut keeps working until disconnected. Disconnect an old shortcut first to switch to browser sign-in. No sync client is needed for the three OAuth services. One account per provider is supported. Managed accounts may need administrator approval.

## Connect a service

![Choose a service in Cloud accounts](images/folio/cloud-start-light.png)

## Find your drive in the sidebar

![Google Drive appears under Mac after sign-in](images/folio/cloud-drive-dark.png)

## Build

The Mac bundle script downloads the pinned rclone v1.76.1 archive from downloads.rclone.org, verifies its SHA-256 and installs a separate helper under Contents/Helpers. For offline builds place the official ZIP in target/cloud-tools first. The raw Rust executable has no bundled helper. The MIT license is included in the bundle. See [rclone source](https://github.com/rclone/rclone/tree/v1.76.1) and [license](../packaging/macos/RCLONE-LICENSE.txt).
