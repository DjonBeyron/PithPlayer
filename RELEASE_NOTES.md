# Pith Player 5.3.2

A Windows video player for people who cut clips out of video. Watch, mark the
moments with `T`, press one button — every mark becomes its own video file, in
seconds, without re-encoding and without losing quality.

## Download

| File | What it is |
|---|---|
| `PithPlayer-5.3.2-setup.exe` | Installer. Offers to download FFmpeg, so cutting works out of the box. |
| `PithPlayer-5.3.2-portable.zip` | Unzip anywhere and run `pith-player.exe`. |

Windows 10 or 11, 64-bit. Nothing else to install.

The portable build needs `ffmpeg.exe` and `ffprobe.exe` next to the player (or
in `PATH`) for cutting; playback works without them.

## What is new in 5.3.2

- **Translation at export reworked.** Records without a Russian translation are
  translated with DeepL first. If that fails (no key, quota, network) the export
  window says why and asks: **Retry**, **Skip** or **Cancel**. *Skip* takes the
  translation from the Russian subtitles at the same time as the bookmark
  (embedded track or an external file); with no Russian subtitles the records go
  without a translation. The translation lands in the database field `rus`.

## Before in 5.3.1

- **Cut fragments go into a folder named after the film or series** — the same
  clean title that is sent to the database. The folder is created inside the
  output folder if it does not exist yet (and is not duplicated if the output
  folder already has that name).

## Before in 5.3.0

- **Russian translation is picked up automatically** when a bookmark is added
  (DeepL), shown and editable in the rename window, and sent to the database in
  the `rus` field (the record name becomes «english - russian», like in
  CodeEditVideo). Bookmarks without a translation get one at export time.
- **Select several bookmarks** (checkboxes + *Select all*) and give them an
  actor in one click from the cast window.
- **The player cannot be closed while cutting or sending to the database**:
  a warning explains why (with an explicit *Close anyway*).
- **Success windows** after sending to the database and after cutting: they do
  not block anything and close together with the player.
- **Database status line** at the bottom of the bookmarks panel: connected /
  no token / unavailable; click to re-check.

## Before in 5.2.1

- **Jump between subtitle lines**: `Shift+Alt+Left / Right` goes to the start of the
  previous / next line (works with a held key; rebind it in Keyboard shortcuts).
- **Jump to a bookmark from the list lands earlier**: by default 3 seconds before
  the mark (Fragment settings → *Jump to a bookmark*, any number of seconds).
  Only for viewing: the mark and the cutting stay where they are.
- **Several actors on one bookmark**: the **+** button in the rename window adds
  another field; in the cast window a *+ add to those already set* switch (or
  holding Shift) adds instead of replacing. In the database they are written as
  `actor1 || actor2`.

## Before in 5.2.0

- **Export goes only to the GitHub database (CodeEditVideo).** The line, the film and the actor are written natively; the export warns if
  the same line for the same film is already there.
- **Bookmarks panel**: double-click the text to edit the name and the actor;
  the rename window is a window of its own, remembers its place (even on a
  second monitor), focuses the right field and can paste from the clipboard
  automatically (switchable). Removing a bookmark starts a 5-second timer with
  a countdown on the icon; click it again to cancel, it keeps running even if
  the panel is closed.
- **Cast without any key**: press A, switch to *Manual*, type the film name,
  add characters and attach a photo from the clipboard or a file. Everything is
  kept in `cast.json` and `manual-photos`, and survives restarts.
- **Text from the frame (OCR, local, open source)**: choose the subtitle zone
  in the menu once; a bookmark with no subtitle line takes the frame of that
  zone and reads the text with a progress bar in its row. If nothing is
  recognized, the default name stays. Latin script.
- **Translate subtitles with DeepL**: hover a line, click «A·Я».
- **New installer**: dark theme; replaces the installed version in the same
  folder; an unchecked-by-default option to delete old bookmark data (a backup
  is always made first, and nothing is deleted if you cancel); on uninstall it
  asks whether to remove your data (default: keep).
- Also: 8K video plays smoothly (NVDEC), instant seeks, faster file switching,
  the GitHub token survives reinstalling, developer mode (three clicks on the
  version in the Update window).

## Where your data lives

Bookmarks, settings, watch positions, the cast cache and the dictionary live in
`%APPDATA%\PithPlayer`. Installing, reinstalling and uninstalling leave them
alone.
