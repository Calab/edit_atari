//! The free cursor: moving into empty space adds nothing until typing.

use atari::Atari;
use retro_core::{Document, EditAction, Editor, Layout, Machine, Pos, WrapMode};

fn setup(lines: &[&str]) -> (Editor, Layout, Atari) {
    let m = Atari::default();
    let doc = Document::from_lines(lines.iter().map(|l| l.as_bytes().to_vec()).collect(), true);
    let mut e = Editor::new(doc, WrapMode::Native, m.default_tab_stops());
    e.free_cursor = true;
    let layout = e.layout(&m, 40, 5);
    (e, layout, m)
}

fn press(e: &mut Editor, l: &Layout, m: &Atari, a: EditAction, n: usize) {
    for _ in 0..n {
        e.apply(a, l, m, false);
    }
}

#[test]
fn moving_adds_nothing_and_typing_pads() {
    let (mut e, l, m) = setup(&["HELLO", "", "AB"]);
    e.doc.set_cursor(Pos { line: 0, col: 5 });
    press(&mut e, &l, &m, EditAction::MoveRight, 15);
    assert_eq!(e.free_offset(), (0, 15));
    assert_eq!(e.doc.line(0), b"HELLO");
    // Down through the empty line and on: the column is kept.
    press(&mut e, &l, &m, EditAction::MoveDown, 2);
    assert_eq!(e.doc.cursor(), Pos { line: 2, col: 2 });
    assert_eq!(e.free_offset(), (0, 18));
    assert_eq!(e.doc.line_count(), 3);
    e.apply(EditAction::Insert(b'X'), &l, &m, false);
    assert_eq!(e.doc.line(2).len(), 21);
    assert_eq!(&e.doc.line(2)[..3], b"AB ");
    assert_eq!(e.doc.line(2)[20], b'X');
    // One undo takes back the padding and the letter.
    e.undo(&l);
    assert_eq!(e.doc.line(2), b"AB");
}

#[test]
fn below_the_last_line_makes_blank_lines() {
    let (mut e, l, m) = setup(&["A"]);
    press(&mut e, &l, &m, EditAction::MoveDown, 3);
    assert_eq!(e.free_offset(), (3, 0));
    assert_eq!(e.doc.line_count(), 1);
    press(&mut e, &l, &m, EditAction::MoveRight, 4);
    e.apply(EditAction::Insert(b'Z'), &l, &m, false);
    assert_eq!(e.doc.line_count(), 4);
    assert_eq!(e.doc.line(3).len(), 5);
    assert_eq!(e.doc.cursor(), Pos { line: 3, col: 5 });
}

#[test]
fn stops_at_the_screen_edge_then_wraps_on() {
    let (mut e, l, m) = setup(&["A", "B"]);
    e.doc.set_cursor(Pos { line: 0, col: 1 });
    // 38 text columns: the last is column 37 (1 character + 36 empty).
    press(&mut e, &l, &m, EditAction::MoveRight, 37);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
    e.doc.set_cursor(Pos { line: 0, col: 1 });
    press(&mut e, &l, &m, EditAction::MoveRight, 36);
    assert_eq!(e.free_offset(), (0, 36));
    // Left from the next line's start goes back to that right edge, not
    // to the end of the text.
    press(&mut e, &l, &m, EditAction::MoveRight, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 1 });
    assert_eq!(e.free_offset(), (0, 36));
    // Off: Left goes to the end of the text as before.
    e.free_cursor = false;
    e.doc.set_cursor(Pos { line: 1, col: 0 });
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.free_offset(), (0, 0));
}

#[test]
fn click_and_backspace() {
    let (mut e, l, m) = setup(&["AB"]);
    e.click_screen(&l, 0, 10, false);
    assert_eq!(e.free_offset(), (0, 8));
    press(&mut e, &l, &m, EditAction::Backspace, 3);
    assert_eq!(e.free_offset(), (0, 5));
    assert_eq!(e.doc.line(0), b"AB");
    // Off: clicks clamp to the text again.
    e.free_cursor = false;
    e.click_screen(&l, 0, 10, false);
    assert_eq!(e.free_offset(), (0, 0));
}

#[test]
fn off_by_default_clamps() {
    let (mut e, l, m) = setup(&["AB", "CDEF"]);
    e.free_cursor = false;
    e.doc.set_cursor(Pos { line: 0, col: 2 });
    press(&mut e, &l, &m, EditAction::MoveRight, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
    assert_eq!(e.free_offset(), (0, 0));
}

#[test]
fn right_at_the_edge_of_the_last_line_stays_put() {
    let (mut e, l, m) = setup(&["A"]);
    e.doc.set_cursor(Pos { line: 0, col: 1 });
    press(&mut e, &l, &m, EditAction::MoveRight, 36);
    assert_eq!(e.free_offset(), (0, 36));
    press(&mut e, &l, &m, EditAction::MoveRight, 3);
    assert_eq!(e.free_offset(), (0, 36));
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 1 });
}

#[test]
fn right_at_the_edge_below_the_text_stays_put() {
    let (mut e, l, m) = setup(&["A"]);
    press(&mut e, &l, &m, EditAction::MoveDown, 2);
    press(&mut e, &l, &m, EditAction::MoveRight, 40);
    let at = e.free_offset();
    assert_eq!(at, (2, 37));
    press(&mut e, &l, &m, EditAction::MoveRight, 3);
    assert_eq!(e.free_offset(), at);
}

#[test]
fn left_from_the_left_edge_goes_to_the_right_edge_above() {
    let (mut e, l, m) = setup(&["HELLO", "", "AB"]);
    e.doc.set_cursor(Pos { line: 2, col: 0 });
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
    assert_eq!(e.free_offset(), (0, 37));
    // Walking left through the empty space.
    press(&mut e, &l, &m, EditAction::MoveLeft, 37);
    assert_eq!(e.free_offset(), (0, 0));
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 5 });
    assert_eq!(e.free_offset(), (0, 32));
    // Below the text: back up onto the last line's right edge.
    e.doc.set_cursor(Pos { line: 2, col: 2 });
    press(&mut e, &l, &m, EditAction::MoveDown, 1);
    assert_eq!(e.free_offset(), (1, 2));
    press(&mut e, &l, &m, EditAction::MoveLeft, 2);
    assert_eq!(e.free_offset(), (1, 0));
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.free_offset(), (0, 35));
    assert_eq!(e.doc.cursor(), Pos { line: 2, col: 2 });
}

#[test]
fn paste_overwrites_in_overwrite_mode() {
    let (mut e, l, _m) = setup(&["12345", "ZZ"]);
    e.free_cursor = false;
    let v = |s: &str| vec![s.as_bytes().to_vec()];
    // Insert mode pushes the text over.
    e.doc.set_cursor(Pos { line: 0, col: 1 });
    e.paste(&v("ab"), &l);
    assert_eq!(e.doc.line(0), b"1ab2345");
    // Overwrite mode replaces from the cursor, in one undo step.
    e.doc.overwrite = true;
    e.doc.set_cursor(Pos { line: 0, col: 1 });
    e.paste(&v("XY"), &l);
    assert_eq!(e.doc.line(0), b"1XY2345");
    e.undo(&l);
    assert_eq!(e.doc.line(0), b"1ab2345");
    // Past the end of the line it just extends it.
    e.doc.set_cursor(Pos { line: 1, col: 1 });
    e.paste(&v("QRS"), &l);
    assert_eq!(e.doc.line(1), b"ZQRS");
    // Several lines: the first replaces the rest of the line, the others
    // are inserted after it.
    e.doc.set_cursor(Pos { line: 0, col: 0 });
    e.paste(&[b"AA".to_vec(), b"BB".to_vec()], &l);
    assert_eq!(e.doc.line(0), b"AA");
    assert_eq!(e.doc.line(1), b"BB");
    assert_eq!(e.doc.line(2), b"ZQRS");
}
