# Changelog

## 0.22.0

### Changed
- Updated to WordCraft 0.22.0. WordFlow changes are kept; the title bar is now the new interface's own, in WordFlow colours.

## 0.19.2

### Changed
- One title bar: the window's title bar and the app's own title row are merged into a single row, blue like Word, with the document name shown once in the middle and the minimize, maximize and close buttons at the right. Set `WORDFLOW_TITLEBAR=system` to bring back the system title bar.
- The File menu's side panel uses Word's blue.
- The Save / Don't Save / Cancel prompt and the other dialogs have a blue title bar with a small white title, like Office.
- The Windows installer is the same for WordFlow, GridFlow and DeckFlow: welcome and licence, install folder, progress, then a finish page that can launch the app.

### Added
- Thumbnails: Explorer shows the first page of Word documents in file icons and previews (for files the app opens by default), and Linux file managers do too.

## 0.19.1

First release of **WordFlow** by FBH, built on WordCraft 0.19.1.

### Added
- New name and logo; developer shown as FBH.
- Windows x64 installer (MSI) and Linux x64 packages (`.deb`, AppImage, `.tar.gz`).
- Update check pointed at this project's own releases.
- The command-line tool `wordcraft-cli` in the installers.

### Removed
- The Discord and ArtCraft community links, the contributors list, and the original's installer layout for macOS, FreeBSD, Flatpak and the web build.

### Notes
- Translations come from WordCraft's catalogs; sentences that now say "WordFlow" appear in English in other languages.
- The Windows installer is signed with the author's own certificate, so Windows shows "Unknown publisher".
- Linux packages were installed and started under WSL only, not on a full desktop.
