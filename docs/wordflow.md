# WordFlow: what differs from WordCraft

WordFlow is built from the WordCraft source and keeps its MIT OR Apache-2.0 licences and copyright notices (see `NOTICE`).
Crate and package names stay `wordcraft-*`; only what a person or the operating system sees changed.

## Changed
- Name WordFlow, developer FBH, new logo (`assets/brand/`, rendered by `assets/brand/make-icons.py`).
- Program `wordflow` / `wordflow.exe`; app id `app.wordflow.WordFlow`; installer identity, publisher FBH.
- The update check (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`) looks at `bharadfi/WordFlow`; release assets are named
  `wordflow-<version>-<platform>-<arch>.<ext>`.
- Windows x64 MSI and Linux x64 `.deb`, AppImage and tarball, built with `packaging/windows/package.ps1` and
  `packaging/linux/package.sh`.

## Removed
- Discord and ArtCraft links and cards; the contributors list; macOS, FreeBSD, Flatpak, nightly and web packaging;
  upstream's continuous-integration workflows (they call the original organisation's shared actions).

## Translations
Interface translations live in the separate craft-i18n repository. Strings renamed to WordFlow are not in those
catalogs, so they appear in English in other languages.

## Build
- Windows: `packaging/windows/package.ps1 -Arch x64` (WiX v5; needs `CRAFT_FONTS_DIR`, `CRAFT_I18N_DIR`).
- Linux: `packaging/linux/package.sh --formats "deb appimage tar"` (needs `nfpm` for the `.deb`).
