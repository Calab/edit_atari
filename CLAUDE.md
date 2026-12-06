# Edit Atari: notes for Claude

A text and BASIC editor for Atari 8-bit computer files (ATASCII text and
tokenized programs from nine Atari languages), for Linux, Windows and macOS.
Written in Rust with SDL2 (bundled, statically linked) and a self-drawn
character grid. GPL-3.0-or-later. Repository: github.com/Calab/edit_atari.
Edit CBM (`~/Coding/edit-cbm`) and Edit CoCo (`~/Coding/edit-coco`) were
built from this code and are maintained separately.

## Status (2026-12-06)
Version 1.8.1 is released (tag `v1.8.1`). 1.8.0 (tag `v1.8.0`) added: the
status bar shows the format's extension, ATASCII text defaults to `.TXT`,
the free cursor, the standard F keys and the Mac ⌥⌘ chords (below), dashes
in crate names, and `atari-disk` from crates.io. 1.8.1 adds Key Click (F6)
to the View menu, SAMPLE.TXT on the very first start, and paste that
overwrites in Overwrite mode (one line replaces as many codes as it has;
several lines: the first replaces the rest of the line, the others are
inserted after it). Steve considers the app finished and works from tester reports.
Untested by hand: the Apple silicon `.dmg` (Steve has no such Mac) and the
Mac ⌥⌘ chords.

## Layout
- `apps/edit-atari`: `main.rs` (the `AppSpec`: name, help text, file types,
  Open/Save filters), `disk.rs` (Atari disk images, the only code that uses
  atari-disk).
- `crates/retro-core`: machine-neutral editor: `Document`, `Editor`,
  `Layout`, `Machine` / `FileFormat` traits, `disk.rs` (the disk interface),
  search, tabs, clipboard, PDF printing.
- `crates/atari`: everything Atari: ATASCII, the BASIC dialects (`basic.rs`,
  `tokenize.rs`, `msbasic.rs`), MAC/65, keyboard rules, fonts, key click,
  PC-text import/export (`pctext.rs`).
- `crates/retro-sdl`: the window, menus, dialogs and pages (`app.rs`,
  `view.rs`, `menu.rs`, `prefs.rs`, `config.rs`, `image_page.rs`,
  `new_image.rs`, `source.rs`, `local_time.rs` ...).
- `tools/fontgen`, `assets/` (fonts, icons, screenshots), `packaging/`
  (linux `.deb` and `install.sh`, windows Inno Setup, macos `Info.plist`),
  `.github/workflows/build.yml`.
- Keep machine-specific code behind the `Machine` / `FileFormat` traits.
  Internal names use dashes (`retro-core`, `retro-sdl`, `edit-atari`); Rust
  code still writes `retro_core`, as Cargo maps it. Display name: "Edit
  Atari". The settings folder migrates from the old id `atari_editor`
  (`legacy_app_id`): keep that id and the old-name clean-up in
  `packaging/linux/install.sh`. The project folder `~/Coding/edit_atari` and
  the GitHub repository `Calab/edit_atari` still have underscores.

## Design decisions (Steve's)
- **Keep SDL.** Menu bar, dialogs and status bar look like a normal desktop
  app and are drawn in the system UI font (`UiFont`, `menu::THEME`); the
  Atari font is only for document text, file names on disk pages and Atari
  text boxes.
- **Keyboard:** CONTROL is the right Ctrl by default (Preferences: Ctrl or
  Alt, left or right; on a Mac the left control key). The left Ctrl is for
  editor commands (Cmd on a Mac). Esc then a key inserts that key's
  character, as on the Atari. The `` ` `` key is the inverse (Fuji) key.
  Tab follows the Atari's tab stops (screen columns 7, 15, 23 ...);
  Shift+Tab sets a stop, CONTROL+Tab clears one.
- **Character sets:** standard and XL/XE international (F7). Custom `.FNT`
  fonts (View > Fonts); `assets/fonts/FNT` has `BIG.FNT` / `BIGINTL.FNT`.
- **Line length:** characters past column 114 (the screen editor's 3 x 38
  logical line) show in orange; the status bar shows the length.
- **Open never converts.** File > Import converts PC text; File > Export
  writes Unicode or ASCII with `{tags}`. Import reads only our own tags and
  Private Use / accented characters; don't chase other ATASCII text
  conventions. Paste is as is. Import offers uppercasing where prudent and
  never changes strings or comments.
- **Free cursor** (View > Free Cursor, F5, Preferences; off by default; not in
  hex view or text boxes): the cursor moves into empty space past a line's
  end or below the last line; spaces and blank lines are added only on
  typing, Space, Enter, Tab or paste, as one undo step. Right at the screen
  edge goes to the next line (stops at the last line's edge); Left at the
  left edge goes to the right edge of the line above. Code: `Editor::free`,
  `free_step`, `click_screen`, `realize`; a click that stays in its cell is
  a click (`press_cell`). Tests: `crates/atari/tests/free_cursor.rs`.
- **First start:** with no settings file yet, the editor opens the bundled
  `SAMPLE.TXT`; afterwards it opens blank (`first_run` in `retro-sdl/src/lib.rs`).
  The View menu lists Key Click (F6) as well as Cursor Flash (Shift+F6).
- **Status bar** shows what the file was identified as and that format's
  default extension (`ATASCII .TXT`, `BASIC XL .BXL`); the title bar shows
  the file's real name. Content, not the extension, identifies the format.
- **No Snap** (its sandbox blocks network drives, which Steve needs for real
  Atari files). Releases are on GitHub only. Help > GitHub Releases opens
  `<repository>/releases` from `Cargo.toml`.

## Function keys and Mac chords (the same plan in all three Edit projects)
F1 help, F2 save, F3 / Shift+F3 find next / previous, F4 40 columns / window
width, Shift+F4 line numbers, F5 free cursor, F6 key click, Shift+F6 cursor
flash, F7 charset, F8 hex view, F9 Preferences, F10 menus. The CONTROL key
side is a Preference only. On a Mac the F keys need Fn, so ⌥⌘K help, C
columns, L line numbers, R free cursor, B cursor flash, I charset, X hex
view; ⌘S, ⌘G / ⇧⌘G and ⌘, are the usual ones. Code: `App::key_down`
(`fkey`, and the `editor_ctrl` block for chords), `menu::shortcut_text`
(what menus show on a Mac), the help text in `view.rs`, `main.rs` and the
README. Keep these in step when adding a key. Only plain F keys act: Shift
or Alt with an F key does nothing except Shift+F3 / F4 / F6.

## File types
Content decides the dialect; the extension is only a hint. Default
extensions: `.BAS` Atari BASIC (any BASIC may use it), `.TUR` Turbo-BASIC
XL, `.ATB` Altirra BASIC, `.AXB` Altirra Extended BASIC, `.BXL` BASIC XL,
`.BXE` BASIC XE, `.BAP` BASIC A+, `.AMB` Microsoft BASIC II, `.M65`
MAC/65. Plain ATASCII text defaults to `.TXT` (new documents are
`UNTITLED.TXT`); `.LST` listings, `.ASM`, `.LGO`, `.PIL`, `.FB`, `.ACT` are
all ATASCII text too. Open and Save dialogs list each language as its own
file type after an "Atari 8-bit files" entry (`OPEN_FILTERS` in `main.rs`;
Help > File Types and the README list them). Save As asks which BASIC for
`.BAS` and refuses a format that can't be written yet. File > Save Listing
As suggests `.LST`. Saving tokenized BASIC: lines with syntax errors show a
dialog (Save Anyway stores them as `ERROR-` lines, as Atari BASIC does);
tokenized lines over 255 bytes block the save and name the line. Every
format reads and writes byte for byte (checked against real Atari output).
Format notes are in `docs/language_details/*.odt`.

## Disk images (the atari-disk crate)
`atari-disk` (`use atari_disk::...`) is Steve's own crate for Atari disk
images, in its own repository: `~/Coding/atari-disk`,
github.com/Calab/atari-disk (MIT OR Apache-2.0, no dependencies). It is
finished and checked in AltirraSDL. Its source documents every public call
with examples: read `~/Coding/atari-disk/src/volume.rs` first, or run
`cargo doc --open` there; its own `CLAUDE.md` holds the decisions behind it.
Change the crate there, not here.

It is a dependency of `apps/edit-atari` (see its `Cargo.toml` for the
version or tag; a path dependency would break GitHub builds). To pick up a
newer release change that line, then run `cargo update -p atari-disk`. Offers: File > Open from Image and Save to
Image (with Create Directory, Rename (F2) and Delete (Delete key) on both
pages), New Image, and dropping an image on the window opens it. A file
opened from an image stays linked to it; Ctrl+S writes back into the image.
Recent Files shows `MYDISK.ATR > SAMPLE.LST`. The image is never kept open:
it is re-read for every action, and if it changed since it was read the
user is warned. Write-protected images are never written. The top
directory is shown as `>` on every OS.

**Where the code is:** `retro_core::disk` (crate `retro-core`) is the machine-neutral interface
(`DiskImages`, `DiskVolume`); `apps/edit-atari/src/disk.rs` is the Atari
version. The pages are in `crates/retro-sdl`: `image_page.rs`, `new_image.rs`
(New Image pop-up: DOS 2.0S / 2.5 / 2.0D, MyDOS, SpartaDOS; formatted data
disks only, not bootable, so no copyrighted DOS ships), `source.rs` (a
document's file, or a file in an image), `local_time.rs` (dates for
SpartaDOS from the OS via FFI, no date crate).

### What the crate does
- Images: `.ATR` and `.XFD`, 128/256/512-byte sectors, ATR write-protect
  flag, raw sector reads and writes.
- File systems: Atari DOS 2 (2.0S, 2.0D, 2.5 enhanced), MyDOS 4.x
  (subdirectories, up to 65535 sectors), SpartaDOS 2.x/3.x and SpartaDOS X
  (subdirectories, dates, hidden/archive flags, volume names). Anything else
  opens as `FileSystem::Raw` (sectors only).
- List, read (all or a byte range), write, rename, move between directories,
  delete (empty directories only), lock/unlock, make directory, set dates
  and flags, check a name, will-it-fit, format blank disks, validate a disk,
  map every sector, make a disk bootable from a DOS disk the user supplies.
- Not done: copying files (read, then write), undelete, DCM/ATX/PRO.

### How to use it
```rust
use atari_disk::{Container, DiskImage, Layout, Timestamp, Volume};

let mut vol = Volume::open(DiskImage::from_bytes(&std::fs::read(path)?)?)?;
for e in vol.list("GAMES")? {          // "" is the top directory
    println!("{} {} bytes", e.name_text(), e.size);
}
let data = vol.read("GAMES>PACMAN.LST")?;
vol.set_overwrite(true);               // or ask the user first
vol.write("GAMES>PACMAN.LST", &data, Some(Timestamp::new(2026, 11, 24, 15, 30, 0)?))?;
std::fs::write(path, vol.image().to_bytes())?; // the editor saves, safely
let blank = Volume::format(Layout::SpartaDouble, Container::Atr)?;
```

### Things that aren't obvious from the API
- **No file I/O in the crate:** the editor reads the image file and writes
  `vol.image().to_bytes()` back (temp file, then replace).
- **Names and paths are ATASCII bytes**, exactly as stored, with `>` between
  directories and no `D:` (`"GAMES>PACMAN.LST"`). `DirEntry::name` is the
  stored bytes: pass it back in paths unchanged and show `name_text()`
  (characters ASCII lacks become `?`). `atari_disk::atascii` converts.
- **`write` refuses to replace an existing file** (`Error::AlreadyExists`)
  unless `set_overwrite(true)`: ask "Replace?" first. Locked files are
  refused (`Error::Locked`) either way: offer Unlock.
- **Lower case is refused** in new names (`Error::BadName`) unless
  `set_auto_uppercase(true)`. `check_name(name)` checks before trying.
- **Dates come from the program:** `write` and `make_dir` take
  `Option<Timestamp>`; `None` leaves a new file undated and keeps a replaced
  file's date. Only SpartaDOS keeps dates.
- **`vol.features()` says which buttons to offer**; `Layout::file_system()
  .features()` does the same before a disk exists.
- **Write-protect is only reported** (`vol.image().write_protected()`): the
  crate still changes the disk; the editor refuses.
- **Every change is all or nothing:** on any error the image is as it was.
- **Errors** (`atari_disk::Error`, `#[non_exhaustive]`, so `match` needs a
  `_` arm) all have plain-English `Display` text fit to show the user.
- **Damaged disks:** on SpartaDOS, changes are refused if anything on the
  disk can't be followed; `vol.validate()` lists the problems.
- **AltirraSDL** with the image mounted read/write can overwrite the
  editor's changes; the docs and README warn the user.

## Samples
`samples/` holds only our own files, shipped in every package (Help > Copy
Samples copies them to a folder the user picks): `SAMPLE.LST`, `.BAS`,
`.ATR`. Other people's programs live in `private/samples/<language>/`
(git-ignored; never commit them; the tests in `crates/atari/tests/samples.rs`
read them and skip when missing). A `.lst` beside a program with the same
name is the machine's own LIST output and is compared byte for byte.
Steve's Atari collection is mounted at `/mnt/NAS_Storage/Retro Computing &
Emulation/Atari computers/` (TOSEC-named; searching the whole NAS is slow);
copy files used for testing into `private/samples/<language>/`. `private/`
and `tmp/` are git-ignored. Method for new formats: write a test `.LST`,
Steve ENTERs / SAVEs / LISTs it in AltirraSDL, then a byte-exact test shows
the differences.

## Releasing
Bump the workspace `version` in `Cargo.toml` and the README download table,
commit, then tag `git tag -a vX.Y.Z`. Pushing a `v*` tag makes the workflow
build and publish eight packages (`.deb`, Inno Setup `.exe`, two `.dmg`, and
archives); Steve pushes `main` and then the tag, so two Actions runs is
expected. `gh` is installed and logged in as Calab (`gh run list`,
`gh run watch`, `gh release view`). The Inno Setup `AppId` GUID must never
change. There is no Apple Developer account, so the README explains the
Gatekeeper workaround.

## Working with Steve
- Steve Norton, the author: expert in the Atari 8-bit machines, new to Rust;
  explain cargo steps plainly. VS Code on Ubuntu. About box: "Author: Steve
  Norton and Claude AI", "Copyright © 2026 Steve Norton".
- **Agree a plan before building anything new:** write it down, ask, wait.
  Plans and hand-off notes to keep go in `private/notes/`.
- Commit only when asked; end commit messages with the Co-Authored-By line
  the session gives. **Push only after asking Steve first.**
- Files for Steve to review (screenshots, samples) go in this project's
  `tmp/`, not the session scratchpad. `tmp/` is git-ignored and can be
  emptied at any time, so nothing to keep goes there; files to keep go in
  `private/` (git-ignored, never commit it). Keep test settings out of
  `~/.config` by pointing `XDG_CONFIG_HOME` at a scratch folder.
- Mimic the real Atari behaviour; check against AltirraSDL.
- CI must pass `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -- -D warnings` and `cargo test --workspace`.

## Related projects
- **atari-disk** (`~/Coding/atari-disk`): the disk-image crate, above.
- **Edit CBM** (`~/Coding/edit-cbm`) and **Edit CoCo** (`~/Coding/edit-coco`)
  keep their own copies of `retro-core` / `retro-sdl`, maintained
  separately by Steve's choice. Port changes by hand. Change either project
  only when Steve asks; if work here means they should be updated too,
  suggest it.
