//! Atari 8-bit ATASCII text editor.
//!
//! Usage: edit-atari [FILE]

// Don't open a console window alongside the editor on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod disk;

use std::path::PathBuf;
use std::process::ExitCode;

use atari::palette;
use atari::{Atari, keyboard::AtariKeyboard};
use retro_sdl::{
    AppSpec,
    render::{ColorModel, Palette},
};

/// The Open and Save dialogs' file types, one per language.
const OPEN_FILTERS: &[(&str, &[&str])] = &[
    ("Atari BASIC", &["BAS"]),
    ("Turbo-BASIC XL", &["TUR"]),
    ("Altirra BASIC", &["ATB"]),
    ("Altirra Extended BASIC", &["AXB"]),
    ("BASIC XL", &["BXL"]),
    ("BASIC XE", &["BXE"]),
    ("BASIC A+", &["BAP"]),
    ("Microsoft BASIC II", &["AMB"]),
    ("FastBASIC", &["FB"]),
    ("MAC/65", &["M65"]),
    ("Listing", &["LST"]),
    ("Assembler source", &["ASM"]),
    ("Atari Logo", &["LGO"]),
    ("Atari PILOT", &["PIL"]),
    ("Action!", &["ACT"]),
    ("ATASCII text", &["TXT"]),
];

/// Help > File Types: the extensions for each language.
const FILE_TYPES: &[&str] = &[
    "FILE TYPES",
    "",
    "Programs as each language SAVEs them (tokenized):",
    "",
    ".BAS  Atari BASIC. Any BASIC below may also be",
    "      saved as .BAS: the dialect is recognized",
    "      from the file itself.",
    ".TUR  Turbo-BASIC XL",
    ".ATB  Altirra BASIC",
    ".AXB  Altirra Extended BASIC",
    ".BXL  OSS BASIC XL",
    ".BXE  OSS BASIC XE",
    ".BAP  OSS BASIC A+",
    ".AMB  Microsoft BASIC II (also LOCKed programs)",
    ".M65  MAC/65 source",
    "",
    "Plain ATASCII text:",
    "",
    ".LST  Program listings (LIST \"D:FILE\")",
    ".ASM  Assembler source (MAC/65, Assembler Editor)",
    ".LGO  Atari Logo (its SAVE writes text)",
    ".PIL  Atari PILOT (its SAVE writes text)",
    ".FB   FastBASIC source",
    ".ACT  Action! source",
    ".TXT  Other text",
    "",
    "Opening reads any of these, whatever its name.",
    "File > Reopen As reads a file as another format.",
    "",
    "Saving: every format above can be saved, tokenized",
    "exactly as its language saves it.",
    "Save As picks the format from the extension you",
    "give, asking which BASIC for .BAS.",
    "File > Save Listing As always saves ATASCII text",
    "(a .LST listing), whatever the name.",
    "A line over 255 bytes tokenized (the BASIC and",
    "MAC/65 limit) stops the save; the message lists",
    "the lines to shorten.",
    "",
    "EXPORT AND IMPORT",
    "",
    "File > Export writes PC text, in one of three forms:",
    "",
    "Atari Font  UTF-8. Atari characters other than ASCII",
    "         are in the Private Use Area (U+E000 +",
    "         code), shown by the EightBit Atari font",
    "         (assets/fonts/atari in the source).",
    "Standard  UTF-8 with ordinary Unicode symbols, for",
    "         any font. Inverse characters other than",
    "         block shapes export as normal ones",
    "         (Export warns first).",
    "ASCII    Plain ASCII with tags for the rest:",
    "         {CTRL-A}..{CTRL-Z}, {CTRL-,} {CTRL-.}",
    "         {CTRL-;}, {ESC}, {UP} {DOWN} {LEFT}",
    "         {RIGHT}, {CLEAR}, {BACK}, {TAB},",
    "         {DEL LINE} {INS LINE} {CLR TAB}",
    "         {SET TAB} {BELL} {DEL CHAR} {INS CHAR},",
    "         and {INV}...{/INV} for inverse.",
    "",
    "File > Import reads a PC text file as ATASCII:",
    "line endings, tags, Private Use and accented",
    "letters are converted; characters with no Atari",
    "equivalent become ?. Save then asks for a name,",
    "so the PC file isn't overwritten.",
    "",
    "A numbered BASIC or assembler listing in lower",
    "case can be converted to capitals on Import;",
    "strings, REM, DATA and comments are kept.",
    "",
    "Open never converts: every byte is read as the",
    "Atari's, so a PC line feed is CTRL-J.",
    "",
    "DISK IMAGES",
    "",
    ".ATR  Disk images (128, 256 or 512-byte sectors)",
    ".XFD  Disk images with 128-byte sectors",
    "",
    "File > Open from Image and Save to Image read and",
    "write the files on Atari DOS 2, MyDOS and",
    "SpartaDOS disks, in their directories too. A file",
    "opened from an image stays linked to it: Save",
    "(Ctrl+S) writes it back into the image.",
    "",
    "Names are typed as the disk's DOS allows them:",
    "lower case becomes capitals, and characters it",
    "can't use are left out. Saving over a file asks",
    "first. SpartaDOS files are dated with the",
    "computer's clock.",
    "",
    "In Save to Image the Format button lists the",
    "formats that can be written. Your choice sets the",
    "extension and decides how the file is written.",
    "",
    "Save to Image can also make a directory (MyDOS,",
    "SpartaDOS) and a new, blank image. New images",
    "have no DOS on them, so they don't boot. In New",
    "Image, Choose Folder... and the File name box say",
    "where it is saved; an existing file is never",
    "overwritten.",
    "",
    "Rename (F2) and Delete (Delete key) change the",
    "selected file or directory, in both pages. Delete",
    "asks first and can't be undone; a directory must",
    "be empty. Locked files (marked *) are refused.",
    "",
    "Write-protected images are never changed.",
    "",
    "Don't save to an image that's mounted in an",
    "emulator: it keeps its own copy of the disk and",
    "can write it back over the editor's changes.",
    "Unmount it, or mount it read-only, first.",
];

const HELP: &[&str] = &[
    "ATARI KEYS",
    "",
    "`               Inverse",
    "CONTROL+letter  Control graphics ($01-$1A)",
    "CONTROL+, . ;   Heart, diamond, spade",
    "CONTROL+- =     Cursor up/down",
    "Esc then key    Insert the key's code instead",
    "                of acting: Esc+arrow inserts",
    "                the arrow character",
    "Esc Esc         Insert the ESC character",
    "Esc Shift+Home  Clear-screen character",
    "Esc Backspace   Backspace character",
    "Esc Tab         Tab character",
    "Esc Delete      Delete-char character",
    "Esc Insert      Insert-char character",
    "Esc CONTROL+2   Bell character",
    "",
    "Keys with no Atari equivalent ({ } ~) are ignored.",
    "",
    "Tab stops start at screen columns 7, 15,",
    "23, 31 and 39 of each row, as at power-up.",
    "",
    "F7 switches to the XL/XE international character",
    "set: accented letters replace the graphics at",
    "$00-$1A, $60 and $7B. With it on, accented letters",
    "typed on the PC keyboard (e.g. é, ñ, ü) are",
    "inserted as their Atari codes.",
];

/// Copyright notice details, for About and Licensing.
const COPYRIGHT_YEAR: &str = "2026";
const COPYRIGHT_HOLDER: &str = "Steve Norton";

/// The authors from Cargo.toml, as "A and B" (or "A, B and C").
fn authors() -> String {
    let names: Vec<&str> = env!("CARGO_PKG_AUTHORS").split(':').collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

/// Program details for Help > About.
fn about() -> String {
    format!(
        "Edit Atari, version {}\n\
         \n\
         A text editor for Atari 8-bit computer files.\n\
         \n\
         Author: {}\n\
         Copyright \u{a9} {COPYRIGHT_YEAR} {COPYRIGHT_HOLDER}\n\
         \n\
         Licensed under the GNU GPL, version 3 or later.\n\
         See Help > Licensing for details.\n\
         \n\
         WARNING: Use at your own risk. There is no warranty.\n\
         You are responsible for your own files: keep backups.\n\
         The authors are not responsible for lost or damaged\n\
         files, disk images or data.\n\
         \n\
         Source code: {}",
        env!("CARGO_PKG_VERSION"),
        authors(),
        env!("CARGO_PKG_REPOSITORY"),
    )
}

/// Everything in the program and its licences, for Help > Licensing.
fn licensing() -> String {
    format!(
        "EDIT ATARI\n\
         Copyright \u{a9} {COPYRIGHT_YEAR} {COPYRIGHT_HOLDER}\n\
         \n\
         This program is free software: you can redistribute it and/or modify \
         it under the terms of the GNU General Public License as published by \
         the Free Software Foundation, either version 3 of the License, or (at \
         your option) any later version. It is distributed in the hope that it \
         will be useful, but WITHOUT ANY WARRANTY; without even the implied \
         warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. The \
         full licence text is at the end of this page.\n\
         \n\
         The source code is available at:\n\
         {}\n\
         \n\
         \n\
         ATARI CHARACTER SET\n\
         \n\
         The Atari characters are converted from the font \"EightBit Atari\" \
         by Steve Boswell, used under the SIL Open Font License 1.1:\n\
         \n\
         {}\n\
         \n\
         INTERFACE FONT\n\
         \n\
         The menus and this page use the system's own fonts. When they can't \
         be found, the built-in Noto Sans and Noto Sans Mono are used, under \
         the SIL Open Font License 1.1:\n\
         \n\
         {}\n\
         \n\
         LIBRARIES BUILT INTO THIS PROGRAM\n\
         \n\
         {}\n\
         \n\
         GNU GENERAL PUBLIC LICENSE\n\
         \n\
         {}",
        env!("CARGO_PKG_REPOSITORY"),
        atari::FONT_LICENSE,
        retro_sdl::ui_font::FALLBACK_LICENSE,
        include_str!("../THIRD_PARTY.txt"),
        include_str!("../../../LICENSE"),
    )
}

fn main() -> ExitCode {
    let file = std::env::args_os().nth(1).map(PathBuf::from);
    let spec = AppSpec {
        title: "Edit Atari",
        app_id: "edit-atari",
        // Versions up to 1.5.0 kept their settings under this name.
        legacy_app_id: Some("atari_editor"),
        machine: Box::new(Atari::default()),
        disks: Some(Box::new(disk::AtariDisks)),
        keyboard: Box::new(AtariKeyboard::new()),
        click: atari::click::key_click,
        // Default Atari text screen: COLOR2 $94 background, COLOR1 $CA
        // luminance text, black border.
        palette: Palette {
            background: (0x1A, 0x55, 0xA8),
            foreground: (0x8C, 0xC4, 0xFF),
            border: (0x00, 0x00, 0x00),
            warning: (0xFF, 0xA8, 0x40),
            selection: (0xF2, 0xC8, 0x4B),
            selection_text: (0x10, 0x1C, 0x40),
        },
        icon: b'A',
        file_types: OPEN_FILTERS,
        colors: Some(ColorModel {
            hues: palette::HUES,
            lums: palette::LUMS,
            lum_step: 2,
            rgb: palette::rgb,
            label: palette::label,
            attract: palette::attract,
            default_text: palette::DEFAULT_TEXT,
            default_background: palette::DEFAULT_BACKGROUND,
            default_border: palette::BORDER,
        }),
        help: HELP,
        file_types_help: FILE_TYPES,
        repository: env!("CARGO_PKG_REPOSITORY"),
        about: about(),
        licensing: licensing(),
    };
    match retro_sdl::run(spec, file) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("edit-atari: {e}");
            ExitCode::FAILURE
        }
    }
}
