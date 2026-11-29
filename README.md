<div align="center">

<img src="assets/brand/wordflow-logo.png" alt="WordFlow" width="150">

# WordFlow

### A fast, private word processor for Windows and Linux.

Write letters, reports, theses and books. Everything runs on your own computer: no account, no telemetry, no cloud.

<br>

[![Download for Windows](https://img.shields.io/badge/Download-Windows%20x64-3f5fe0?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/bharadfi/WordFlow/releases/latest)
[![Download for Linux](https://img.shields.io/badge/Download-Linux%20x64-1f2937?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/bharadfi/WordFlow/releases/latest)

![Version](https://img.shields.io/badge/version-0.19.1-3f5fe0?style=flat-square)
![Written in Rust](https://img.shields.io/badge/written%20in-Rust-b7410e?style=flat-square&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2e7d32?style=flat-square)
![Privacy](https://img.shields.io/badge/no%20account-no%20telemetry-1f2937?style=flat-square)

<br>

<img src="docs/images/wordflow-hero.png" alt="WordFlow showing the ribbon and a document" width="92%">

</div>

<br>

## Why WordFlow

<table>
<tr>
<td width="33%" valign="top">

### ⚡ Fast
A native Rust application. It opens in a blink and stays smooth in long documents.

</td>
<td width="33%" valign="top">

### 🔒 Private
Your documents never leave your PC. No account, no tracking, no cloud processing.

</td>
<td width="33%" valign="top">

### 📄 Familiar
A ribbon, styles, tables, track changes, references and mail merge, right where you expect them.

</td>
</tr>
<tr>
<td valign="top">

### 🗂️ Many formats
Opens and saves Word documents and templates, OpenDocument, RTF, Markdown, HTML, LaTeX and plain text.

</td>
<td valign="top">

### 🔊 Reads to you
Read Aloud speaks the document with your system voice.

</td>
<td valign="top">

### 🤖 Scriptable
A command-line tool converts and inspects documents with no window, for batches and AI assistants.

</td>
</tr>
</table>

<br>

## A look inside

<table>
<tr>
<td width="50%"><img src="docs/images/wordflow-dark.png" alt="Dark mode"><br><sub><b>Dark mode</b></sub></td>
<td width="50%"><img src="docs/images/wordflow-design.png" alt="The Design tab"><br><sub><b>The Design tab</b></sub></td>
</tr>
</table>

<br>

## File types

| Kind | Extensions | What WordFlow does |
|---|---|---|
| Word document | `.docx` | open and save |
| Word macro-enabled document | `.docm` | open and save (macros are kept, never run) |
| Word template / macro-enabled template | `.dotx`, `.dotm` | open and save |
| Word 97-2003 document / template | `.doc`, `.dot` | open (save as `.docx`) |
| OpenDocument text | `.odt` | open and save |
| Rich Text | `.rtf` | open and save |
| Web page | `.html` | open and save |
| Markdown, LaTeX, plain text | `.md`, `.tex`, `.txt` | open and save |
| PDF | `.pdf` | export |

<br>

## Download

Get the newest installers from the **[Releases page](https://github.com/bharadfi/WordFlow/releases/latest)**.

<details>
<summary><b>🪟 Windows (x64)</b></summary>

1. Download `wordflow-<version>-windows-x64.msi`.
2. Run it and choose where to install (for you only, or for everyone on the PC).
3. Windows may say **Unknown publisher**. The installer is signed with the author's own certificate, not one from a public authority. Check the SHA-256 in the release notes against the file, then choose *More info*, *Run anyway*.

</details>

<details>
<summary><b>🐧 Linux (x64): Ubuntu, Zorin OS, Debian, Mint and relatives</b></summary>

**`.deb` package** (recommended for Zorin OS and Ubuntu):

```bash
sudo apt install ./wordflow-<version>-linux-x86_64.deb
```

**AppImage** (any distribution, no install):

```bash
chmod +x wordflow-<version>-linux-x86_64.AppImage
./wordflow-<version>-linux-x86_64.AppImage
```

</details>

<details>
<summary><b>⌨️ Command line</b></summary>

The installers include `wordcraft-cli`:

```bash
wordcraft-cli convert report.docx report.pdf
wordcraft-cli text report.docx
wordcraft-cli inspect report.docx
```

</details>

<br>

## Staying up to date

*Help ▸ Check for updates* looks at this project's own [releases](https://github.com/bharadfi/WordFlow/releases) and offers a newer version. WordFlow asks GitHub for the newest release when it starts and sends no personal data.

<br>

## Build it yourself

```bash
git clone https://github.com/bharadfi/WordFlow.git
cd WordFlow
cargo build --release -p wordcraft -p wordcraft-cli
```

More in [docs/wordflow.md](docs/wordflow.md).

<br>

## About

WordFlow is made by **FBH**. It is built on the open-source [WordCraft](https://github.com/storytold/wordcraft) project, whose licences and copyright notices are kept in [NOTICE](NOTICE), [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). Third-party fonts, icons and libraries and their licences are listed in [ATTRIBUTION.md](ATTRIBUTION.md).

WordFlow is released under **MIT OR Apache-2.0**.

<div align="center">
<br>
<sub>Made by FBH · Fast · Private · Open source</sub>
</div>
