//! Editing keys for the one-line name boxes (File name, Rename, Volume name
//! and so on): the cursor, a selection, Shift with the movement keys,
//! moving and deleting by words, and Ctrl+A / C / X / V.
//!
//! The text is a list of units: bytes (`u8`) in the machine's codes for the
//! boxes that hold Atari names, or characters (`char`) for plain text such
//! as a folder path. A box keeps its text and a [`Sel`]; [`key`] and
//! [`insert`] change them. The clipboard is passed in a [`Clip`], so this
//! code needs no window.

use sdl2::keyboard::Keycode as K;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::menu::THEME;

/// The modifiers that matter, as the app works them out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keys {
    pub shift: bool,
    /// The editor's shortcut key: Ctrl on Windows and Linux, Cmd on a Mac.
    pub ctrl: bool,
    /// Option on a Mac (words), which Windows and Linux don't use.
    pub option: bool,
}

/// One unit of text: a byte of machine code, or a character.
pub trait Unit: Copy {
    /// Part of a word, for moving and deleting by words.
    fn is_word(self) -> bool;
}

impl Unit for u8 {
    fn is_word(self) -> bool {
        self.is_ascii_alphanumeric()
    }
}

impl Unit for char {
    fn is_word(self) -> bool {
        self.is_alphanumeric()
    }
}

/// The clipboard, for one key press: `paste` is filled in by the caller
/// (text already in the box's units) when the key is Ctrl+V; `copied` is
/// set by a Ctrl+C or Ctrl+X, for the caller to put on the clipboard.
#[derive(Debug)]
pub struct Clip<T = u8> {
    pub paste: Option<Vec<T>>,
    pub copied: Option<Vec<T>>,
}

impl<T> Default for Clip<T> {
    fn default() -> Self {
        Self {
            paste: None,
            copied: None,
        }
    }
}

/// Where the cursor is, and the other end of the selection (if there is
/// one and it isn't empty).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sel {
    pub cursor: usize,
    pub anchor: Option<usize>,
}

impl Sel {
    /// The cursor at the end of text `len` long.
    pub fn at_end(len: usize) -> Self {
        Self {
            cursor: len,
            anchor: None,
        }
    }

    /// The selected part as (start, end), if any of it is selected.
    pub fn range(&self) -> Option<(usize, usize)> {
        self.anchor
            .filter(|&a| a != self.cursor)
            .map(|a| (a.min(self.cursor), a.max(self.cursor)))
    }
}

/// What a box accepts: the code a typed or pasted one becomes (`None`:
/// not allowed) and the longest text.
pub struct Rules<'a, T = u8> {
    pub filter: &'a dyn Fn(T) -> Option<T>,
    pub max: usize,
}

/// The start of the word before `pos` (or of the one `pos` is in).
fn word_left<T: Unit>(text: &[T], mut pos: usize) -> usize {
    while pos > 0 && !text[pos - 1].is_word() {
        pos -= 1;
    }
    while pos > 0 && text[pos - 1].is_word() {
        pos -= 1;
    }
    pos
}

/// The start of the word after `pos`: past this word and what follows it.
fn word_right<T: Unit>(text: &[T], mut pos: usize) -> usize {
    while pos < text.len() && text[pos].is_word() {
        pos += 1;
    }
    while pos < text.len() && !text[pos].is_word() {
        pos += 1;
    }
    pos
}

/// Where each character boundary of a box fell when it was last drawn:
/// (offset in the text, x in pixels). A click picks the nearest.
#[derive(Debug, Clone, Default)]
pub struct Edges(Vec<(usize, i32)>);

impl Edges {
    pub fn new(v: Vec<(usize, i32)>) -> Self {
        Self(v)
    }

    /// The offset of the boundary nearest to pixel `x`, if any was drawn.
    pub fn at(&self, x: i32) -> Option<usize> {
        self.0
            .iter()
            .min_by_key(|(_, ex)| (ex - x).abs())
            .map(|&(offset, _)| offset)
    }
}

/// The boundaries of `len` characters `cell` pixels wide, from `x`.
pub fn cell_edges(x: i32, cell: i32, len: usize) -> Edges {
    Edges((0..=len).map(|i| (i, x + i as i32 * cell)).collect())
}

/// A mouse click at character boundary `at`: the cursor goes there; with
/// Shift the selection stretches to it; a double click selects the word
/// (or the run of marks) there.
pub fn click<T: Unit>(text: &[T], sel: &mut Sel, at: usize, shift: bool, double: bool) {
    let at = at.min(text.len());
    if double && !text.is_empty() {
        let i = at.min(text.len() - 1);
        let class = text[i].is_word();
        let mut lo = i;
        while lo > 0 && text[lo - 1].is_word() == class {
            lo -= 1;
        }
        let mut hi = i + 1;
        while hi < text.len() && text[hi].is_word() == class {
            hi += 1;
        }
        *sel = Sel {
            cursor: hi,
            anchor: Some(lo),
        };
    } else if shift {
        sel.anchor.get_or_insert(sel.cursor.min(text.len()));
        sel.cursor = at;
    } else {
        *sel = Sel::at_end(at);
    }
}

/// Delete the selection, if there is one. Whether there was.
fn delete_selection<T>(text: &mut Vec<T>, sel: &mut Sel) -> bool {
    let Some((lo, hi)) = sel.range() else {
        sel.anchor = None;
        return false;
    };
    text.drain(lo..hi);
    *sel = Sel::at_end(lo);
    true
}

/// Type or paste `codes`: they replace the selection, and the ones the
/// rules refuse (or that won't fit) are left out.
pub fn insert<T: Unit>(text: &mut Vec<T>, sel: &mut Sel, codes: &[T], rules: &Rules<T>) {
    let codes: Vec<T> = codes.iter().filter_map(|&c| (rules.filter)(c)).collect();
    if codes.is_empty() {
        return;
    }
    delete_selection(text, sel);
    sel.cursor = sel.cursor.min(text.len());
    for c in codes {
        if text.len() >= rules.max {
            break;
        }
        text.insert(sel.cursor, c);
        sel.cursor += 1;
    }
}

/// Whether the key is a paste (Ctrl+V or Shift+Insert): the caller then
/// fills in `Clip::paste` before calling [`key`].
pub fn is_paste(k: K, keys: Keys) -> bool {
    (keys.ctrl && k == K::V) || (keys.shift && !keys.ctrl && k == K::INSERT)
}

/// An editing key. Whether the box used it.
pub fn key<T: Unit>(
    text: &mut Vec<T>,
    sel: &mut Sel,
    k: K,
    keys: Keys,
    clip: &mut Clip<T>,
    rules: &Rules<T>,
) -> bool {
    let mac = cfg!(target_os = "macos");
    sel.cursor = sel.cursor.min(text.len());
    if keys.ctrl && k == K::A {
        *sel = Sel {
            cursor: text.len(),
            anchor: Some(0),
        };
        return true;
    }
    // Copy, cut and paste: Ctrl+C / X / V, and the older Ctrl+Insert,
    // Shift+Delete and Shift+Insert.
    let plain_shift = keys.shift && !keys.ctrl;
    let copy = (keys.ctrl && k == K::C) || (keys.ctrl && !keys.shift && k == K::INSERT);
    let cut = (keys.ctrl && k == K::X) || (plain_shift && k == K::DELETE);
    if copy || cut {
        if let Some((lo, hi)) = sel.range() {
            clip.copied = Some(text[lo..hi].to_vec());
            if cut {
                delete_selection(text, sel);
            }
        }
        return true;
    }
    if is_paste(k, keys) {
        if let Some(codes) = clip.paste.take() {
            insert(text, sel, &codes, rules);
        }
        return true;
    }
    // By words: Ctrl on Windows and Linux, Option on a Mac (where Cmd
    // goes to the ends of the line).
    let by_word = if mac { keys.option } else { keys.ctrl };
    let to_end = mac && keys.ctrl;
    let (cursor, len) = (sel.cursor, text.len());
    let target = match k {
        K::LEFT if to_end => 0,
        K::RIGHT if to_end => len,
        K::LEFT if by_word => word_left(text, cursor),
        K::RIGHT if by_word => word_right(text, cursor),
        K::LEFT => cursor.saturating_sub(1),
        K::RIGHT => (cursor + 1).min(len),
        K::HOME => 0,
        K::END => len,
        K::BACKSPACE | K::DELETE => {
            if delete_selection(text, sel) {
                return true;
            }
            let (lo, hi) = match (k, by_word) {
                (K::BACKSPACE, true) => (word_left(text, cursor), cursor),
                (K::BACKSPACE, false) => (cursor.saturating_sub(1), cursor),
                (_, true) => (cursor, word_right(text, cursor)),
                (_, false) => (cursor, (cursor + 1).min(len)),
            };
            text.drain(lo..hi);
            *sel = Sel::at_end(lo);
            return true;
        }
        _ => return false,
    };
    let moving_by_arrow = matches!(k, K::LEFT | K::RIGHT) && !by_word && !to_end;
    match (keys.shift, sel.range()) {
        (true, _) => {
            sel.anchor.get_or_insert(cursor);
            sel.cursor = target;
        }
        // Left or Right with a selection just collapses it.
        (false, Some((lo, hi))) if moving_by_arrow => {
            *sel = Sel::at_end(if k == K::LEFT { lo } else { hi });
        }
        (false, _) => *sel = Sel::at_end(target),
    }
    true
}

/// Draw the selection and cursor behind a box of text in the machine's
/// characters (`cell` pixels each, the text starting at `x`, `y`), and
/// give the pieces of text to draw over them, as (x, y, codes, colour).
/// The cursor is a block with the character under it reversed; a
/// selection is highlighted.
pub fn mark_glyphs(
    canvas: &mut Canvas<Window>,
    (x, y): (i32, i32),
    cell: i32,
    text: &[u8],
    sel: &Sel,
    focused: bool,
) -> Vec<(i32, i32, Vec<u8>, Color)> {
    let t = &THEME;
    let white = Color::RGB(0xFF, 0xFF, 0xFF);
    let at = |i: usize| x + i as i32 * cell;
    let cursor = sel.cursor.min(text.len());
    if focused && let Some((lo, hi)) = sel.range() {
        let hi = hi.min(text.len());
        let lo = lo.min(hi);
        canvas.set_draw_color(t.highlight);
        let _ = canvas.fill_rect(Rect::new(
            at(lo),
            y,
            ((hi - lo) as i32 * cell).max(1) as u32,
            cell as u32,
        ));
        return vec![
            (at(0), y, text[..lo].to_vec(), t.text),
            (at(lo), y, text[lo..hi].to_vec(), t.highlight_text),
            (at(hi), y, text[hi..].to_vec(), t.text),
        ];
    }
    let mut out = vec![(at(0), y, text.to_vec(), t.text)];
    if focused {
        canvas.set_draw_color(t.text);
        let _ = canvas.fill_rect(Rect::new(at(cursor), y, cell as u32, cell as u32));
        if let Some(&c) = text.get(cursor) {
            out.push((at(cursor), y, vec![c], white));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Rules = Rules {
        filter: &|c| Some(c),
        max: 12,
    };

    fn run(text: &str, at: usize, steps: &[(K, Keys)]) -> (String, Sel, Clip) {
        let mut t = text.as_bytes().to_vec();
        let mut sel = Sel::at_end(at);
        let mut clip = Clip::default();
        for &(k, keys) in steps {
            key(&mut t, &mut sel, k, keys, &mut clip, &ANY);
        }
        (String::from_utf8(t).unwrap(), sel, clip)
    }

    const PLAIN: Keys = Keys {
        shift: false,
        ctrl: false,
        option: false,
    };
    const SHIFT: Keys = Keys {
        shift: true,
        ctrl: false,
        option: false,
    };
    // The "by word" modifier on every platform.
    #[cfg(not(target_os = "macos"))]
    const WORD: Keys = Keys {
        shift: false,
        ctrl: true,
        option: false,
    };
    #[cfg(target_os = "macos")]
    const WORD: Keys = Keys {
        shift: false,
        ctrl: false,
        option: true,
    };
    const CTRL: Keys = Keys {
        shift: false,
        ctrl: true,
        option: false,
    };

    #[test]
    fn shift_arrows_select_and_arrows_collapse() {
        let (_, sel, _) = run("ABCDEF", 3, &[(K::LEFT, SHIFT), (K::LEFT, SHIFT)]);
        assert_eq!(sel.range(), Some((1, 3)));
        let (_, sel, _) = run(
            "ABCDEF",
            3,
            &[(K::LEFT, SHIFT), (K::LEFT, SHIFT), (K::LEFT, PLAIN)],
        );
        assert_eq!((sel.cursor, sel.range()), (1, None));
        let (_, sel, _) = run(
            "ABCDEF",
            3,
            &[(K::LEFT, SHIFT), (K::LEFT, SHIFT), (K::RIGHT, PLAIN)],
        );
        assert_eq!((sel.cursor, sel.range()), (3, None));
    }

    #[test]
    fn words() {
        let (_, sel, _) = run("ONE TWO.THREE", 13, &[(K::LEFT, WORD)]);
        assert_eq!(sel.cursor, 8);
        let (_, sel, _) = run("ONE TWO.THREE", 13, &[(K::LEFT, WORD), (K::LEFT, WORD)]);
        assert_eq!(sel.cursor, 4);
        let (_, sel, _) = run("ONE TWO.THREE", 0, &[(K::RIGHT, WORD)]);
        assert_eq!(sel.cursor, 4);
        let (t, _, _) = run("ONE TWO", 7, &[(K::BACKSPACE, WORD)]);
        assert_eq!(t, "ONE ");
        let (t, _, _) = run("ONE TWO", 0, &[(K::DELETE, WORD)]);
        assert_eq!(t, "TWO");
    }

    #[test]
    fn clicks() {
        let mut sel = Sel::at_end(0);
        let text = b"ONE TWO.THREE";
        click(text, &mut sel, 5, false, false);
        assert_eq!(sel, Sel::at_end(5));
        click(text, &mut sel, 11, true, false);
        assert_eq!(sel.range(), Some((5, 11)));
        click(text, &mut sel, 5, false, true);
        assert_eq!(sel.range(), Some((4, 7)));
        click(text, &mut sel, 7, false, true);
        assert_eq!(sel.range(), Some((7, 8)));
        // A click past the end goes to the end.
        click(text, &mut sel, 99, false, false);
        assert_eq!(sel, Sel::at_end(13));
        let edges = cell_edges(10, 8, 3);
        assert_eq!(edges.at(25), Some(2));
        assert_eq!(edges.at(500), Some(3));
        assert_eq!(edges.at(-40), Some(0));
    }

    #[test]
    fn clipboard() {
        let mut t = b"ABCDEF".to_vec();
        let mut sel = Sel::at_end(6);
        let mut clip = Clip::default();
        key(&mut t, &mut sel, K::A, CTRL, &mut clip, &ANY);
        assert_eq!(sel.range(), Some((0, 6)));
        key(&mut t, &mut sel, K::C, CTRL, &mut clip, &ANY);
        assert_eq!(clip.copied.take(), Some(b"ABCDEF".to_vec()));
        key(&mut t, &mut sel, K::X, CTRL, &mut clip, &ANY);
        assert!(t.is_empty());
        assert_eq!(clip.copied.take(), Some(b"ABCDEF".to_vec()));
        clip.paste = Some(b"XYZ".to_vec());
        key(&mut t, &mut sel, K::V, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"XYZ");
        // The older keys: Ctrl+Insert copies, Shift+Delete cuts and
        // Shift+Insert pastes.
        key(&mut t, &mut sel, K::HOME, PLAIN, &mut clip, &ANY);
        key(&mut t, &mut sel, K::RIGHT, SHIFT, &mut clip, &ANY);
        key(&mut t, &mut sel, K::INSERT, CTRL, &mut clip, &ANY);
        assert_eq!(clip.copied.take(), Some(b"X".to_vec()));
        key(&mut t, &mut sel, K::DELETE, SHIFT, &mut clip, &ANY);
        assert_eq!(t, b"YZ");
        assert_eq!(clip.copied.take(), Some(b"X".to_vec()));
        clip.paste = Some(b"Q".to_vec());
        key(&mut t, &mut sel, K::INSERT, SHIFT, &mut clip, &ANY);
        assert_eq!(t, b"QYZ");
        key(&mut t, &mut sel, K::HOME, PLAIN, &mut clip, &ANY);
        key(&mut t, &mut sel, K::DELETE, PLAIN, &mut clip, &ANY);
        assert_eq!(t, b"YZ");
        key(&mut t, &mut sel, K::A, CTRL, &mut clip, &ANY);
        key(&mut t, &mut sel, K::DELETE, PLAIN, &mut clip, &ANY);
        assert!(t.is_empty());
        // Pasting over a selection, cut to fit.
        key(&mut t, &mut sel, K::A, CTRL, &mut clip, &ANY);
        clip.paste = Some(b"0123456789ABCDEF".to_vec());
        key(&mut t, &mut sel, K::V, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"0123456789AB");
    }

    #[test]
    fn typing_replaces_the_selection_and_obeys_the_rules() {
        let digits = Rules {
            filter: &|c: u8| c.is_ascii_digit().then_some(c),
            max: 5,
        };
        let mut t = b"12345".to_vec();
        let mut sel = Sel {
            cursor: 4,
            anchor: Some(1),
        };
        insert(&mut t, &mut sel, b"a9b8", &digits);
        assert_eq!(t, b"1985");
        assert_eq!(sel, Sel::at_end(3));
    }
}
