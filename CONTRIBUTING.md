# Contributing to Folio

Folio is an independent macOS adaptation of [Arke](https://github.com/Koimsurai/Arke). File [bugs and feature requests](https://github.com/HapochkaV/Folio/issues/new/choose) here for the Mac version. Include the Folio version, macOS version and a short example. Redact personal information from screenshots and paths.

Use the [Mac build instructions](README.md#installation). Keep platform work in the macOS adapters where possible. Run `cargo test --locked -p arke-app --lib -- mac_ --test-threads=1` for the Mac regression suite. Update the translation catalogs, [changelog](CHANGELOG.md) and [upstream record](docs/UPSTREAM_SYNC.md) when applicable.

Keep the upstream attribution and license notices. Contributions are distributed under [AGPL-3.0-only](LICENSE).
