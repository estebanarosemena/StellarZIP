<div align="center">

# 🪐 StellarZIP

**A very light, free alternative to WinRAR.**
Open, extract and create archives in a calm window of their own. No trial, no nag screen, no account, nothing leaves your computer.

[![License: GPL v3](https://img.shields.io/badge/license-GPLv3-FF7A66.svg)](LICENSE)
![Windows | macOS | Linux](https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux-9ED6FF.svg)
![Rust + Slint](https://img.shields.io/badge/Rust-Slint-F4C26B.svg)

</div>

## 📑 Contents

- [What it is](#-what-it-is)
- [Formats](#-formats)
- [How it works](#-how-it-works)
- [Settings](#-settings)
- [Getting started](#-getting-started)
- [Privacy](#-privacy)
- [How it's built](#-how-its-built)
- [Roadmap](#-roadmap)
- [License and credits](#-license-and-credits)

## ✨ What it is

StellarZIP is the archive side of the Stellar family, next to [StellarHub](https://github.com/estebanarosemena/StellarHub),
[StellarVisor](https://github.com/estebanarosemena/StellarVisor) and
[StellarConvert](https://github.com/estebanarosemena/StellarConvert). It does what people actually use WinRAR for, and
leaves out the rest: open an archive, see what is inside, extract all of it or a few files, make a new archive, put a
password on it, test that it is not damaged.

- **One window per archive.** Like WinRAR, every instance is independent: double-click an archive and it opens in its
  own window; drop files on the program and a new window makes the archive. There is no file browser to wander around in.
- **Completely free.** GPLv3, no trial period, no registration, no upsell.
- **It has the Stellar look**: the same deep-space palette, starfield, glass panels, curves and sounds as the other
  three, with the same settings.
- **Fast and small.** Rust, drawn by [Slint](https://slint.dev) on the GPU (a software renderer is the fallback), and
  every archive is read and written in a stream: a 20 GB archive does not need 20 GB of memory.

## 📦 Formats

| | Open and extract | Create | Password |
| --- | :---: | :---: | :---: |
| ZIP (Deflate, BZip2, Zstandard), and everything that is a ZIP inside: JAR, APK, DOCX, XLSX, EPUB, CBZ... | ✅ | ✅ | ✅ AES-256 |
| 7Z | ✅ | ✅ | ✅ AES-256, names hidden |
| **RAR** (1.3 to 7, also with hidden names) | ✅ | ✅ with WinRAR installed | ✅ |
| TAR | ✅ | | |
| TAR.GZ · TAR.XZ · TAR.BZ2 · TAR.ZST | ✅ | ✅ | |
| GZ · XZ · BZ2 · ZST · Z (single files) | ✅ | | |
| **CAB** (Microsoft Cabinet) | ✅ | | |
| **ISO** (ISO 9660 with Joliet and Rock Ridge names) | ✅ | | |
| LZH / LHA · ARJ · ACE · ARC / PAK · ZOO · HA · SQ · UC2 and other older formats | ✅ | | ✅ where the format has one |

The format is recognised by the file's contents, not by its name, so a `.zip` that is really a `.7z` still opens.
Everything above is built in: no other program is needed.

**With [7-Zip](https://www.7-zip.org) installed** (free; StellarZIP finds it by itself and never downloads anything),
it also opens **DMG**, WIM, VHD, VHDX, VMDK, SquashFS, RPM, DEB, CPIO, CHM, MSI, XAR/PKG, UDF-only disc images and
more. Without it, StellarZIP says so and where to get it.

**RAR can be opened, and created through your own WinRAR.** The RAR format is proprietary, so nobody but WinRAR can
write it. If WinRAR is installed, *RAR* appears among the formats and StellarZIP asks WinRAR's command line program to
make the archive, saying that an outside program does the work. If it is not installed, StellarZIP offers to install it
with winget (Windows' package manager) when you press a button; the download is winget's, StellarZIP has no network
code. WinRAR is shareware (free to try). The same button installs 7-Zip when a format needs it. The other
read-only formats stay read-only. Split archives (`.part1.rar`, `.7z.001`) are not supported yet.

## 🧭 How it works

- **Open**: double-click an archive, or drop it on the window. The list shows folders and files with their size,
  packed size and date; you can sort, search inside the archive, select several files, and double-click a file to open
  it with the program that handles it.
- **Extract**: all of it, or just what you selected. The default is a folder named like the archive next to it, or
  directly next to it when the archive already has a single folder inside. Files that exist are never replaced by
  accident: the new one gets a number (or replace and skip, if you prefer).
- **Create**: drop files and folders, choose the format, the level (Store, Fast, Normal, Best) and a password, and
  press the button. An archive that already exists is never overwritten, and a half-written one is removed if you stop.
- **Test**: reads every file in the archive and tells you if something is damaged.
- **Safe by default**: names that try to climb out of the destination (`../`) are refused.

Command line, for the context menu and scripts:

```text
stellarzip archive.zip                  open it
stellarzip --add file1 folder2 ...      new archive from these
stellarzip --extract-here archive.zip   extract next to the archive
```

## ⚙️ Settings

Opened from the gear in the top bar, shared by every window and kept in one JSON file you can export and import:

| Section | What you can change |
| --- | --- |
| **Sounds** | all sounds, volume, and four groups: interface, notifications, tasks, system |
| **Background** | the stars, how many, the nebula |
| **Animation** | intensity (minimum, normal, maximum), lighter effects |
| **Extraction** | what to do with a file that exists, where files go, show the folder when done |
| **Compression** | the starting format and level, show the new archive when it is made |
| **General** | remember the window |
| **Data** | export, import and reset settings |

## 🚀 Getting started

**Windows** (10 and 11, 64 bit): download from the [releases page](https://github.com/estebanarosemena/StellarZIP/releases):

- `StellarZIP-<version>-windows-x64-setup.exe`, the installer. It installs for you alone without asking for
  administrator rights (or for all users if you choose to), and lets you pick:
  - **Open with**: StellarZIP is offered for ZIP, RAR, 7Z, TAR, ISO, CAB and the other archive types.
  - **The right-click menu**: *Add with StellarZIP* on any file or folder (*Add to archive...*, *Compress to ZIP*,
    *Compress to 7Z*) and *Extract with StellarZIP* on archives (*Open*, *Extract here*, *Extract to a folder*).
    Select many files and you still get one window. On Windows 11 it is under *Show more options*.
  - A desktop icon. Uninstalling removes everything it added, including the menu and the associations.
- `StellarZIP-<version>-windows-x64-portable.zip`, no installation: unzip it anywhere (a USB stick too). It keeps its
  settings in a `StellarZIP-data` folder next to the program and writes nothing to the registry.

The installers are not signed yet, so Windows SmartScreen may ask you to confirm ("More info", "Run anyway"). Each
release lists the SHA-256 checksums in `SHA256SUMS.txt`.

macOS and Linux packages are on the [roadmap](#-roadmap).

**From the source** (Rust 1.80 or newer; on Windows the Visual Studio Build Tools):

```bash
git clone https://github.com/estebanarosemena/StellarZIP.git
cd StellarZIP
cargo run --release
```

To build the Windows packages yourself, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run
`pwsh packaging/windows/build.ps1`. Pushing a tag such as `v0.1.0` makes GitHub Actions build and publish them.

A portable copy is any copy with an empty file called `portable` beside the program.

## 🔒 Privacy

StellarZIP has no account, no telemetry and no network code at all: archives are processed on your computer and the
only thing it keeps is its settings file. See [PRIVACY.md](PRIVACY.md).

## 🛠️ How it's built

- **Rust** and **Slint** (GPL-3.0), with the winit backend and the femtovg GPU renderer.
- Archives: `zip`, `sevenz-rust2`, `tar`, `flate2`, `xz2`, `bzip2` and `zstd`; `unarc-rs` for RAR, CAB, LZH, ARJ and the older formats; ISO 9660 is read by the program itself. No other program is needed.
- Sounds with `rodio`; native dialogs with `rfd`; the recycle bin with `trash`.
- The design system (Orbital, observatory glass) is StellarHub's: see [DESIGN.md](DESIGN.md) and [PRODUCT.md](PRODUCT.md).

```text
src/archive.rs     the engine: detect, list, extract, create, test (with tests)
src/legacy.rs      RAR, CAB, LZH, ARJ, ACE... (read only)
src/iso.rs         ISO 9660 with Joliet and Rock Ridge (read only)
src/external.rs    DMG, WIM, VHD... through 7-Zip when it is installed
src/controller.rs  the window's logic: browsing, jobs, settings, the sky
src/cli.rs         one window for many files chosen in Explorer
src/settings.rs    the shared settings file
src/sound.rs       the Orbital sounds, embedded in the program
ui/                the Slint interface
assets/            fonts, icons and sounds
packaging/         the Windows installer and portable build
tools/             scripts that draw the icon
```

## 🗺️ Roadmap

- [x] RAR, CAB, ISO and the classic read-only formats; DMG and others through 7-Zip
- [ ] Split archives (`.part1.rar`, `.7z.001`)
- [x] Add to and delete from an existing ZIP, 7Z or TAR archive
- [ ] Making split archives, and a recovery record
- [x] Windows installer, portable build, file associations and the classic right-click menu
- [ ] The Windows 11 right-click menu (it needs a signed package) and code signing
- [ ] macOS and Linux packages
- [ ] The eight languages of the other Stellar apps
- [ ] Light mode and the three themes
- [ ] Updates from GitHub, as the other apps

## 📜 License and credits

Free software under the **GNU GPLv3** license (see [LICENSE](LICENSE)). Created by Esteban Arosemena and Claude.

Unbounded and Onest fonts (SIL OFL). Sounds: *Orbital*, an original set made for StellarHub (CC0); the soft hover
sound is based on "UI hover" by unfa on Freesound (CC0); the notification sound is "UI_Single_Set 2_01" from "UI Utility
Pack Vol 1" by JC Sounds on OpenGameArt (CC BY 4.0).
