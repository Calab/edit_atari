//! The hex view: the bytes the document would be saved as, in rows of
//! an offset, eight bytes in hex and the bytes as the Atari's own
//! characters, as writing the bytes to the screen would show them.
//! Read-only.

use crate::app::App;

/// One screen row: its codes (ATASCII, so a character of reverse video
/// has bit 7 set), and how many of the first are the offset.
pub struct HexRow {
    pub codes: Vec<u8>,
    pub address: usize,
}

/// Bytes to a row.
const PER_ROW: usize = 8;

impl App {
    /// The bytes Save would write now.
    fn hex_bytes(&self) -> Vec<u8> {
        let text = self.spec.machine.text_format();
        let format = if self.format.can_encode() {
            self.format
        } else {
            text
        };
        format
            .encode(&self.editor.doc)
            .map(|e| e.bytes)
            .unwrap_or_default()
    }

    /// The hex view's screen rows for a screen `cols` wide: eight bytes
    /// to a row, a row wider than the screen wraps.
    pub fn hex_rows(&self, cols: usize) -> Vec<HexRow> {
        let m = self.spec.machine.as_ref();
        let bytes = self.hex_bytes();
        let text = |s: &str| -> Vec<u8> {
            s.chars()
                .map(|c| m.code_for_char(c).unwrap_or_else(|| m.space()))
                .collect()
        };
        let cols = cols.max(1);
        let mut out = Vec::new();
        let mut push = |codes: Vec<u8>, address: usize| {
            for (i, chunk) in codes.chunks(cols).enumerate() {
                out.push(HexRow {
                    codes: chunk.to_vec(),
                    address: if i == 0 { address } else { 0 },
                });
            }
        };
        if bytes.is_empty() {
            push(text("(no bytes)"), 0);
        }
        for (n, row) in bytes.chunks(PER_ROW).enumerate() {
            let mut codes = text(&format!("{:04X} ", n * PER_ROW));
            for (i, b) in row.iter().enumerate() {
                if i > 0 {
                    codes.push(m.space());
                }
                codes.extend(text(&format!("{b:02X}")));
            }
            // Short last row: the characters stay in their column.
            for _ in row.len()..PER_ROW {
                codes.extend([m.space(); 3]);
            }
            codes.push(m.space());
            // The characters are what writing each byte to the screen
            // would show (the byte is a screen code, not ATASCII), in
            // reverse video from $80.
            codes.extend(row.iter().map(|&b| m.code_for_screen_code(b) | (b & 0x80)));
            push(codes, 4);
        }
        out
    }

    /// The first and last offsets the view shows, if it shows any bytes.
    pub fn hex_range(&self) -> Option<(usize, usize)> {
        let len = self.hex_bytes().len();
        (len > 0).then(|| (0, len - 1))
    }

    /// The width of the widest row, in characters.
    pub fn hex_width(&self) -> usize {
        self.hex_rows(usize::MAX / 2)
            .iter()
            .map(|r| r.codes.len())
            .max()
            .unwrap_or(1)
    }

    /// How many bytes the view shows.
    pub fn hex_len(&self) -> usize {
        self.hex_bytes().len()
    }

    /// Scroll the hex view by `by` rows, staying within the file.
    pub fn hex_scroll(&mut self, by: isize, f: &crate::app::Frame) {
        let total = self.hex_rows(f.layout.text_cols).len();
        let last = total.saturating_sub(f.layout.rows);
        if let Some(top) = &mut self.hex {
            *top = (*top as isize + by).clamp(0, last as isize) as usize;
        }
    }

    /// A key in the hex view: true if it was used (or is one that would
    /// otherwise edit the hidden text); false lets it go on as a command.
    pub fn hex_key(
        &mut self,
        k: sdl2::keyboard::Keycode,
        ctrl: bool,
        alt: bool,
        f: &crate::app::Frame,
    ) -> bool {
        use sdl2::keyboard::Keycode as K;
        let page = f.layout.rows.saturating_sub(1).max(1) as isize;
        match k {
            K::ESCAPE => self.hex = None,
            K::UP => self.hex_scroll(-1, f),
            K::DOWN => self.hex_scroll(1, f),
            K::PAGEUP => self.hex_scroll(-page, f),
            K::PAGEDOWN => self.hex_scroll(page, f),
            K::HOME => self.hex_scroll(isize::MIN / 2, f),
            K::END => self.hex_scroll(isize::MAX / 2, f),
            // Function keys act as usual.
            K::F1 | K::F2 | K::F3 | K::F4 | K::F5 | K::F6 | K::F7 | K::F8 | K::F9 | K::F10 => {
                return false;
            }
            // Ctrl shortcuts act as usual; so does Alt+letter, for the menus.
            _ if ctrl || alt => return false,
            _ => {}
        }
        true
    }
}
