# What's new

## 0.1.0 (unreleased)
The first version.

- Opens, lists, extracts and tests ZIP, 7Z, TAR, TAR.GZ, TAR.XZ, TAR.BZ2, TAR.ZST and single GZ, XZ, BZ2 and ZST files;
  the format is recognised by the file's contents.
- Also opens **RAR** (1.3 to 7, with passwords and hidden names), **CAB**, **ISO** (Joliet and Rock Ridge), LZH, ARJ, ACE,
  ARC, ZOO and other older formats, built in; and DMG, WIM, VHD, SquashFS, RPM, DEB and more through 7-Zip when it is
  installed (nothing is downloaded).
- Creates RAR by asking the installed WinRAR (and says so); if it is missing, a button installs WinRAR or 7-Zip with
  winget.
- Creates ZIP, 7Z, TAR.GZ, TAR.XZ, TAR.BZ2 and TAR.ZST, with four levels; ZIP and 7Z with an AES-256 password.
- Windows installer (per user or all users) and a portable zip; "Open with" for the archive types and a right-click
  menu: Add to archive, Compress to ZIP or 7Z, Open, Extract here, Extract to a folder.
- A real settings icon is the only button in the top bar; everything else (new window, sounds, outside programs) lives
  in Settings.
- A branded installer in seven languages, with an option to delete the settings when uninstalling.
- Adds files to, and deletes entries from, ZIP, 7Z and TAR archives (drop files on the window, or Add and Delete).
  The archive is rewritten safely: nothing changes unless it all works.
- One window per archive; drag and drop; progress with speed and a stop button.
- Never overwrites by accident, refuses names that climb out of the destination, removes a half-written archive.
- StellarHub's look: the deep-space sky, glass panels and Orbital sounds.
- Settings: sounds, background, animation, extraction, compression, general and data, shared by every window.
