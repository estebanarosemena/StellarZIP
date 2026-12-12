# StellarZIP: product context

## What it is
A very light, free alternative to WinRAR: open, extract and create archives. One small desktop app (Rust + Slint, drawn
on the GPU) in which every window is its own instance, the way WinRAR works. The archive side of the Stellar family,
next to StellarHub, StellarVisor and StellarConvert; its look, settings, sounds, licence and (later) languages and
updates are theirs.

## Users
- **People who just received an archive**: a ZIP from a friend, a RAR from a download, a 7Z of a game mod. They want
  to see what is inside and press one button, without a trial window asking them to buy anything.
- **People who need to send many files as one**: photos for a form, a project folder for a colleague. They want a
  password sometimes, a smaller size sometimes, and a file that opens everywhere.
- **Developers and sysadmins**: tar.gz and tar.zst every day, a command line for scripts, and the certainty that
  nothing gets overwritten or extracted outside its folder.
- **Former WinRAR users** who want exactly what they used, minus the clutter.

## What it is not
WinRAR has dozens of functions almost nobody opens: a built-in file manager, wizards, benchmarks, comment editors,
SFX builders, themes, a "favorites" list, repair tools. StellarZIP leaves them out on purpose. The test for a feature:
*would someone who only extracts and compresses miss it?* If not, it does not go in.

## Surfaces (one window each)
- **Empty**: a greeting, *Add files* and *Open an archive*, a drop area. Not a file browser.
- **Archive**: header (name, format, count, size, locked), search, *Test*, *Show*; the breadcrumb and the list
  (name, size, packed, modified, sortable, multi-select, double click opens a folder or a file); the foot with where
  it will be extracted and the primary button.
- **New archive**: the files to add on the left; name, format, level, password, originals and place on the right; the
  primary button *Create archive*.
- **Job**: one card for progress (current file, bytes, speed, stop), result (what was done, *Show*) or error.
- **Settings**: a drawer from the right, in StellarHub's sections.

## Brand commitments (StellarHub's, pinned by the owner)
- Space, galaxy, stellar: the animated starfield, the deep-space palette and the nebula wash stay.
- Coral `#FF7A66` and ice `#9ED6FF` are the accents; coral is for one thing per view.
- StellarHub's planet-with-orbit mark is the identity.
- Unbounded (display) + Onest (text), both bundled. StellarHub's Orbital sounds.

## Constraints
- Light above all: a small program, a start in a moment, no web view, no background service.
- Never overwrite without being told, never extract outside the destination, never leave a half-written file.
- Streams, not memory: archives bigger than the RAM must work.
- Nothing is faked: a format the program can only read says so (RAR can be opened, never created); a format that cannot be created does not appear in the list of formats to create; a control that
  does nothing does not exist.
- Writing: sentence case, no ALL-CAPS labels (format names are names, in capitals: ZIP, 7Z), no emojis in the
  interface, no purple gradients.
- Layouts are designed for 1100 x 700 and hold from 900 x 600.
- Free, open source, GPLv3, no telemetry and no network code.
