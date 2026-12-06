//! Drawing the window: menu bar, character grid, status bar, overlays.

use retro_core::WrapMode;
use sdl2::clipboard::ClipboardUtil;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;

use crate::app::{App, Frame, Overlay};
use crate::find_page;
use crate::menu::{self, THEME};
use crate::render::Grid;
use crate::ui_font::UiFont;

impl App {
    pub fn draw<'t>(
        &mut self,
        canvas: &mut Canvas<Window>,
        atlas: &mut Texture,
        (font, mono, small, gutter): (
            &mut UiFont<'t>,
            &mut UiFont<'t>,
            &mut UiFont<'t>,
            &mut UiFont<'t>,
        ),
        f: &Frame,
        clipboard: &ClipboardUtil,
    ) {
        let colors = self.screen_colors();
        canvas.set_draw_color(colors.border);
        canvas.clear();

        if self.overlay == Overlay::None {
            // The machine's screen: text area background, then the text.
            let screen_cols = f.layout.left_margin + f.layout.text_cols;
            canvas.set_draw_color(colors.background);
            let _ = canvas.fill_rect(Rect::new(
                f.origin_x,
                f.text_top,
                screen_cols as u32 * f.cell,
                f.layout.rows as u32 * f.cell,
            ));
            let mut grid = Grid {
                canvas,
                atlas,
                cell: f.cell,
                origin_x: f.origin_x,
                origin_y: f.text_top,
            };
            if let Some(top) = self.hex {
                let rows = self.hex_rows(f.layout.text_cols);
                let text = colors.text;
                // The offsets are a little dimmer than the bytes.
                let mix = |a: u8, b: u8| ((u16::from(a) * 3 + u16::from(b)) / 4) as u8;
                let offset = Color::RGB(
                    mix(text.r, colors.background.r),
                    mix(text.g, colors.background.g),
                    mix(text.b, colors.background.b),
                );
                for (r, row) in rows.iter().skip(top).take(f.layout.rows).enumerate() {
                    let col = f.layout.left_margin;
                    grid.codes(col, r, &row.codes, text);
                    if row.address > 0 {
                        // Draw the offset over again in its own colour.
                        let n = row.address.min(row.codes.len());
                        grid.fill(col, r, n, colors.background);
                        grid.codes(col, r, &row.codes[..n], offset);
                    }
                }
            } else {
                self.draw_text(&mut grid, f);
            }
            if f.gutter_w > 0 && self.hex.is_none() {
                self.draw_line_numbers(canvas, gutter, f);
            }
        } else {
            // Pages of plain text (licences) read best in a monospace font.
            let page_font = if self.overlay == Overlay::Licensing {
                &mut *mono
            } else {
                &mut *font
            };
            self.draw_overlay(canvas, page_font, f);
        }

        self.draw_status(canvas, font, f);

        // The Find panel, under the menus.
        if let Some(mut p) = self.find.take() {
            // Atari characters in its fields at twice their size (more on
            // high-DPI displays), whatever the zoom.
            let cell = 8 * (2.0 * self.ratio).round().max(1.0) as i32;
            let found = self.found_rect(f);
            p.draw(
                canvas,
                small,
                &self.find_view(),
                f.width,
                (f.text_top, f.status_top),
                found,
                self.prefs_pad,
                cell,
            );
            let focused = p.focused();
            for &(field, r) in &p.fields {
                self.draw_field(canvas, atlas, field, r, cell, p.active && field == focused);
            }
            self.find = Some(p);
        }

        // Menu bar last, so an open menu covers the text.
        let menus = std::mem::take(&mut self.menus);
        let state = self.menu;
        self.geom = menu::draw(
            canvas,
            font,
            &menus,
            &self.context_menu,
            &state,
            (f.width, f.height),
            self.pad,
            &|c| self.item_state(c, clipboard),
        );
        self.menus = menus;

        // The disk image page, under any dialog it leads to (Replace?).
        if let Some(mut p) = self.image_page.take() {
            let cell = 8 * (2.0 * self.ratio).round().max(1.0) as i32;
            p.draw(
                canvas,
                small,
                atlas,
                (f.width, f.height),
                self.prefs_pad,
                cell,
                crate::render::rgb(self.spec.palette.warning),
            );
            self.image_page = Some(p);
        }
        if let Some(d) = &mut self.dialog {
            d.draw(canvas, font, (f.width, f.height), self.pad);
        }
        if let Some(mut p) = self.prefs.take() {
            p.draw(
                canvas,
                small,
                &self.prefs_view(),
                (f.width, f.height),
                self.prefs_pad,
            );
            self.prefs = Some(p);
        }
        if let Some(mut p) = self.fonts.take() {
            let cell = 8 * (2.0 * self.ratio).round().max(1.0) as i32;
            p.draw(
                canvas,
                small,
                &self.fonts_view(),
                (f.width, f.height),
                self.prefs_pad,
                cell,
            );
            self.fonts = Some(p);
        }
        if let Some(mut p) = self.print.take() {
            p.draw(
                canvas,
                small,
                &self.print_view(),
                (f.width, f.height),
                self.prefs_pad,
            );
            self.print = Some(p);
        }
    }

    /// Where the selection (the found text) is on screen, or the cursor
    /// if nothing is selected: the rows it spans, for the Find panel to
    /// keep clear of. `None` if it's scrolled out of view.
    fn found_rect(&self, f: &Frame) -> Option<Rect> {
        let doc = &self.editor.doc;
        let (a, b) = self
            .editor
            .selection()
            .unwrap_or((doc.cursor(), doc.cursor()));
        let layout = &f.layout;
        let (row_a, col_a) = layout.locate(doc, a);
        let (row_b, col_b) = layout.locate(doc, b);
        let top = self.editor.top;
        if row_b < top || row_a >= top + layout.rows {
            return None;
        }
        let cell = f.cell as i32;
        let x = |col: usize| f.origin_x + (layout.left_margin + col) as i32 * cell;
        let y = |row: usize| f.text_top + (row as i32 - top as i32) * cell;
        // One row: just the text; several: the full width of those rows.
        let (x0, x1) = if row_a == row_b {
            (x(col_a), x(col_b.max(col_a + 1)))
        } else {
            (x(0), x(layout.text_cols))
        };
        Some(Rect::new(
            x0,
            y(row_a.max(top)),
            (x1 - x0).max(1) as u32,
            ((row_b.min(top + layout.rows - 1) - row_a.max(top) + 1) as i32 * cell) as u32,
        ))
    }

    /// An Atari text field of the Find panel in `r`: its text in the
    /// screen's colours, scrolled to keep the cursor in view, with the
    /// selection, and the cursor when it has the focus.
    fn draw_field(
        &mut self,
        canvas: &mut Canvas<Window>,
        atlas: &mut Texture,
        field: find_page::Field,
        r: Rect,
        cell: i32,
        focused: bool,
    ) {
        let c = self.screen_colors();
        let i = usize::from(field == find_page::Field::ReplaceText);
        let e = if i == 0 {
            &self.find_field
        } else {
            &self.replace_field
        };
        let line = e.doc.line(0);
        let cursor = e.doc.cursor().col;
        let cols = (r.width() as i32 / cell).max(1) as usize;
        let scroll = &mut self.field_scroll[i];
        if cursor < *scroll {
            *scroll = cursor;
        } else if cursor >= *scroll + cols {
            *scroll = cursor + 1 - cols;
        }
        let scroll = *scroll;
        canvas.set_draw_color(c.background);
        let _ = canvas.fill_rect(r);
        let mut grid = Grid {
            canvas,
            atlas,
            cell: cell as u32,
            origin_x: r.x(),
            origin_y: r.y(),
        };
        let end = line.len().min(scroll + cols);
        if scroll < end {
            grid.codes(0, 0, &line[scroll..end], c.text);
        }
        if let Some((a, b)) = e.selection() {
            let (s0, s1) = (a.col.max(scroll), b.col.min(scroll + cols));
            for (x, &code) in (s0..s1).map(|c| c - scroll).zip(&line[s0..s1.max(s0)]) {
                grid.fill(x, 0, 1, c.selection);
                grid.codes(x, 0, &[code], c.selection_text);
            }
        }
        if focused && self.cursor_visible() && cursor >= scroll && cursor < scroll + cols {
            let code = line
                .get(cursor)
                .copied()
                .unwrap_or(self.spec.machine.space());
            grid.fill(cursor - scroll, 0, 1, c.text);
            grid.codes(cursor - scroll, 0, &[code], c.background);
        }
    }

    /// Each line's number (counting from 1) in the column left of the
    /// text, beside the line's first row; the cursor's line brighter.
    fn draw_line_numbers(&self, canvas: &mut Canvas<Window>, font: &mut UiFont, f: &Frame) {
        let c = self.screen_colors();
        let mix = |a: u8, b: u8| ((u16::from(a) * 11 + u16::from(b) * 9) / 20) as u8;
        let dim = Color::RGB(
            mix(c.text.r, c.border.r),
            mix(c.text.g, c.border.g),
            mix(c.text.b, c.border.b),
        );
        let layout = &f.layout;
        let cell = f.cell as i32;
        // Numbers end a character's width before the text, and sit on
        // the same baseline as the Atari characters (their bottom row
        // is the space between lines).
        let right = f.gutter_x + f.gutter_w as i32 - cell;
        let baseline = cell * 7 / 8;
        let current = self.editor.doc.cursor().line;
        let top = self.editor.top;
        let mut row = 0usize;
        for (i, line) in self.editor.doc.lines().iter().enumerate() {
            if row >= top + layout.rows {
                break;
            }
            if row >= top {
                let s = (i + 1).to_string();
                let x = right - font.measure(&s);
                let y = f.text_top + (row - top) as i32 * cell + baseline - font.baseline();
                let color = if i == current { c.text } else { dim };
                font.draw(canvas, x, y, &s, color);
            }
            row += layout.rows_for_len(line.len());
        }
    }

    fn draw_text(&self, grid: &mut Grid, f: &Frame) {
        let c = self.screen_colors();
        let (fg, bg, warn) = (c.text, c.background, c.warning);
        let (sel_bg, sel_fg) = (c.selection, c.selection_text);
        let layout = &f.layout;
        let doc = &self.editor.doc;
        let w = layout.text_cols;
        let warn_col = self.config.warning_column().unwrap_or(usize::MAX);
        let sel = self.editor.selection();
        let mut row = 0usize; // absolute screen row of the current line's first row
        for (i, line) in doc.lines().iter().enumerate() {
            let rows = layout.rows_for_len(line.len());
            // Selected columns of this line; `len + 1` includes the line end.
            let sel_cols = sel.and_then(|(a, b)| {
                if i < a.line || i > b.line {
                    return None;
                }
                let s0 = if i == a.line { a.col } else { 0 };
                let s1 = if i == b.line { b.col } else { line.len() + 1 };
                (s0 < s1).then_some((s0, s1))
            });
            for r in 0..rows {
                let abs = row + r;
                if abs < self.editor.top {
                    continue;
                }
                let screen = abs - self.editor.top;
                if screen >= layout.rows {
                    break;
                }
                let start = (r * w).min(line.len());
                let end = ((r + 1) * w).min(line.len());
                // Characters past the warning column use the warning colour.
                let split = warn_col.clamp(start, end);
                grid.codes(layout.left_margin, screen, &line[start..split], fg);
                grid.codes(
                    layout.left_margin + split - start,
                    screen,
                    &line[split..end],
                    warn,
                );
                // Selection: its own colours, so inverse characters
                // still look inverse inside it.
                if let Some((s0, s1)) = sel_cols {
                    let (c0, c1) = (s0.max(r * w), s1.min((r + 1) * w));
                    for c in c0..c1 {
                        let x = layout.left_margin + c - r * w;
                        grid.fill(x, screen, 1, sel_bg);
                        if let Some(&code) = line.get(c) {
                            grid.codes(x, screen, &[code], sel_fg);
                        }
                    }
                }
            }
            row += rows;
            if row >= self.editor.top + layout.rows {
                break;
            }
        }

        // Cursor: the character under it in inverse colours -- inverse of
        // the selection's colours when it's on a selected character, so
        // the selection still shows there.
        let cur = doc.cursor();
        let (fg, bg) = if sel.is_some_and(|(a, b)| a <= cur && cur < b) {
            (sel_fg, sel_bg)
        } else {
            (fg, bg)
        };
        let (crow, cx) = layout.locate(doc, cur);
        // The free cursor in empty space: below the text, past a line's end.
        let (below, pad) = self.editor.free_offset();
        let (crow, cx) = if below > 0 {
            (crow + below, pad)
        } else {
            (crow, cx + pad)
        };
        if self.cursor_visible() && crow >= self.editor.top && crow < self.editor.top + layout.rows
        {
            let screen = crow - self.editor.top;
            let code = doc
                .line(cur.line)
                .get(cur.col)
                .filter(|_| pad == 0 && below == 0)
                .copied()
                .unwrap_or(self.spec.machine.space());
            grid.fill(layout.left_margin + cx, screen, 1, fg);
            grid.codes(layout.left_margin + cx, screen, &[code], bg);
        }
    }

    fn draw_status(&self, canvas: &mut Canvas<Window>, font: &mut UiFont, f: &Frame) {
        let t = &THEME;
        let (pad, h) = (self.pad, self.bar_height);
        let y = f.status_top;
        canvas.set_draw_color(t.bar);
        let _ = canvas.fill_rect(Rect::new(0, y, f.width, h as u32));
        canvas.set_draw_color(t.border);
        let _ = canvas.draw_line((0, y), (f.width as i32, y));
        let ty = y + pad / 2;

        // Right-hand indicators, separated by thin lines.
        let doc = &self.editor.doc;
        let cur = doc.cursor();
        let mut parts: Vec<(String, Color)> = Vec::new();
        let len = doc.line(cur.line).len();
        if self.config.warning_column().is_some_and(|w| len > w) {
            parts.push((
                format!("Line too long: {len}"),
                Color::RGB(0xC0, 0x40, 0x00),
            ));
        }
        if let Some((a, b)) = self.editor.selection() {
            let n: usize = doc
                .text_range(a, b)
                .iter()
                .map(|l| l.len() + 1)
                .sum::<usize>()
                - 1;
            parts.push((format!("{n} selected"), t.text));
        }
        if self.hex.is_some() {
            let n = self.hex_len();
            let bytes = if n == 1 { "byte" } else { "bytes" };
            parts.push((format!("Hex view: {n} {bytes}"), t.highlight));
        } else {
            let (below, pad) = self.editor.free_offset();
            parts.push((
                format!(
                    "Ln {}, Col {}",
                    cur.line + 1 + below,
                    (if below > 0 { 0 } else { cur.col }) + 1 + pad
                ),
                t.text,
            ));
        }
        for ind in self.spec.keyboard.indicators() {
            let label = match ind {
                "INV" => "Inverse",
                "ESC" => "Esc",
                other => other,
            };
            parts.push((label.into(), t.highlight));
        }
        let m = &self.spec.machine;
        // The file's type: "Atari BASIC", "ATASCII"...
        // and the extension it is saved with: "ATASCII .TXT".
        parts.push((
            format!("{} .{}", self.format.status_name(), self.format.extension()),
            t.text,
        ));
        if m.charset() != 0 {
            parts.push((m.charsets()[m.charset()].into(), t.text));
        }
        parts.push((
            if doc.overwrite { "Overwrite" } else { "Insert" }.into(),
            t.text,
        ));
        parts.push((
            match self.editor.wrap {
                // The screen's size in characters; "Fixed" after the
                // columns when they are the machine's.
                WrapMode::Native => format!(
                    "{} Fixed x {}",
                    self.spec.machine.screen_columns(),
                    f.layout.rows
                ),
                WrapMode::Window => format!("{} x {}", f.layout.text_cols, f.layout.rows),
            },
            t.text,
        ));

        let gap = pad * 3;
        let mut x = f.width as i32 - pad;
        let mut right_start = x;
        for (s, color) in parts.iter().rev() {
            let w = font.measure(s);
            x -= w;
            if x < pad * 20 {
                break;
            }
            font.draw(canvas, x, ty, s, *color);
            right_start = x;
            x -= gap / 2;
            canvas.set_draw_color(t.border);
            let _ = canvas.draw_line((x, y + pad / 2), (x, y + h - pad / 2));
            x -= gap / 2;
        }

        let left = match &self.message {
            _ if self.overlay != Overlay::None => {
                "Esc closes  \u{b7}  arrows, Page Up/Down, scroll".into()
            }
            Some(m) => m.clone(),
            None => format!(
                "{}{}",
                self.source_label(),
                if doc.is_modified() { " (modified)" } else { "" }
            ),
        };
        // Clip the left text so it doesn't run into the indicators.
        let mut left = left;
        while !left.is_empty() && pad + font.measure(&left) > right_start - gap {
            left.pop();
        }
        font.draw(canvas, pad, ty, &left, t.text);
    }

    fn draw_overlay(&mut self, canvas: &mut Canvas<Window>, font: &mut UiFont, f: &Frame) {
        let t = &THEME;
        let pad = self.pad;
        let top = f.text_top;
        let height = f.status_top - top;
        canvas.set_draw_color(Color::RGB(0xFF, 0xFF, 0xFF));
        let _ = canvas.fill_rect(Rect::new(0, top, f.width, height.max(0) as u32));
        let x = pad * 3;
        let max_w = f.width as i32 - x * 2;

        // Each display line: an optional key column and the text.
        let text = match self.overlay {
            Overlay::Help => self.help_text(),
            Overlay::FileTypes => self.spec.file_types_help.join("\n"),
            _ => String::new(),
        };
        let lines: Vec<(Option<String>, String)> = match self.overlay {
            Overlay::Help | Overlay::FileTypes => {
                let entries = join_help_lines(&text);
                let key_w = entries
                    .iter()
                    .filter_map(|(k, _)| k.as_deref())
                    .map(|k| font.measure(k))
                    .max()
                    .unwrap_or(0);
                // Each paragraph is wrapped to the window's width (the
                // source's own line breaks only join or separate them).
                let mut out = Vec::new();
                for (key, text) in entries {
                    let room = if key.is_some() {
                        (max_w - key_w - pad * 3).max(0)
                    } else {
                        max_w
                    };
                    for (i, piece) in wrap_words(font, &text, room).into_iter().enumerate() {
                        // Later rows of a keyed entry sit under its text.
                        let key = match (&key, i) {
                            (Some(k), 0) => Some(k.clone()),
                            (Some(_), _) => Some(String::new()),
                            (None, _) => None,
                        };
                        out.push((key, piece));
                    }
                }
                out
            }
            _ => wrap_text(font, &self.spec.licensing, max_w),
        };
        let key_w = lines
            .iter()
            .filter_map(|(k, _)| k.as_deref())
            .map(|k| font.measure(k))
            .max()
            .unwrap_or(0);

        let lh = font.line_height();
        let visible = ((height - pad * 2) / lh).max(1) as usize;
        self.overlay_top = self.overlay_top.min(lines.len().saturating_sub(visible));
        let mut y = top + pad;
        for (key, text) in lines.iter().skip(self.overlay_top).take(visible) {
            match key {
                Some(k) => {
                    font.draw(canvas, x, y, k, t.text);
                    font.draw(canvas, x + key_w + pad * 3, y, text, t.text);
                }
                None => {
                    font.draw(canvas, x, y, text, t.text);
                }
            }
            y += lh;
        }
    }

    fn help_text(&self) -> String {
        // The editor's own shortcuts: Command on macOS, Ctrl elsewhere.
        let shortcuts = if cfg!(target_os = "macos") {
            "Menus  Option+F / E / V / H, or F10\n\
             \u{2318}N / O / S  New / Open / Save\n\
             \u{21E7}\u{2318}S  Save As\n\
             \u{2318}P  Print to PDF\n\
             \u{2318}Z / \u{21E7}\u{2318}Z  Undo / Redo\n\
             \u{2318}X / C / V  Cut / Copy / Paste\n\
             \u{2318}A  Select all\n\
             \u{2318}F  Find (and replace)\n\
             \u{2318}G / \u{21E7}\u{2318}G  Find next / previous\n\
             \u{2325}\u{2318}F  Replace\n\
             \u{2318}L  Go to line number\n\
             Shift+arrows  Select text (or drag with the mouse)\n\
             \u{2325}\u{2190} / \u{2325}\u{2192}  Previous / next word (Shift selects)\n\
             \u{2318}\u{2191} / \u{2318}\u{2193}  Start / end of file\n\
             \u{2318}\u{2190} / \u{2318}\u{2192}  Start / end of line\n\
             \u{2318}+ / -  Zoom in / out\n\
             Control-click  Right-click menu\n\
             \u{2318},  Preferences\n"
        } else {
            "Menus  Alt+F / Alt+E / Alt+V / Alt+H, or F10\n\
             Ctrl+N / O / S  New / Open / Save\n\
             Ctrl+Shift+S  Save As\n\
             Ctrl+P  Print to PDF\n\
             Ctrl+Z / Ctrl+Y  Undo / Redo\n\
             Ctrl+X / C / V  Cut / Copy / Paste\n\
             Ctrl+A  Select all\n\
             Ctrl+F  Find (and replace)\n\
             Ctrl+H  Replace\n\
             Ctrl+G  Go to line number\n\
             Shift+arrows  Select text (or drag with the mouse)\n\
             Ctrl+Left / Right  Previous / next word (Shift selects)\n\
             Ctrl+Home / End  Start / end of file\n\
             Ctrl+ + / -  Zoom in / out\n\
             Ctrl+,  Preferences\n"
        };
        // The F keys; on a Mac with the ⌥⌘ chord that does the same.
        let fkeys = if cfg!(target_os = "macos") {
            "F1 / \u{2325}\u{2318}K  This keyboard help\n\
             F2 / \u{2318}S  Save\n\
             F3 / Shift+F3  Find next / previous (\u{2318}G / \u{21E7}\u{2318}G)\n\
             F4 / \u{2325}\u{2318}C  40 columns / window width\n\
             Shift+F4 / \u{2325}\u{2318}L  Show / hide line numbers\n\
             F5 / \u{2325}\u{2318}R  Free cursor on/off (move into empty space and type there)\n\
             F6  Key click on/off\n\
             Shift+F6 / \u{2325}\u{2318}B  Flashing / steady cursor\n\
             F7 / \u{2325}\u{2318}I  Standard / international character set\n\
             F8 / \u{2325}\u{2318}X  Hex view of the bytes Save would write (Esc or F8 closes; Print prints it)\n\
             F9 / \u{2318},  Preferences\n\
             F10  Menus\n\
             \n\
             On a Mac the F keys need Fn held, unless System Settings > Keyboard has \"Use F1, F2, etc. keys as standard function keys\" on. The \u{2325}\u{2318} chords always work."
        } else {
            "F1  This keyboard help\n\
             F2  Save\n\
             F3 / Shift+F3  Find next / previous\n\
             F4 / Shift+F4  40 columns / window width; show / hide line numbers\n\
             F5  Free cursor on/off (move into empty space and type there)\n\
             F6 / Shift+F6  Key click on/off; flashing / steady cursor\n\
             F7  Standard / international character set\n\
             F8  Hex view of the bytes Save would write (Esc or F8 closes; Print prints it)\n\
             F9  Preferences\n\
             F10  Menus"
        };
        let mut s = format!(
            "{} - KEYBOARD\n\
             \n\
             {shortcuts}\
             Drop files on the window to open them (one per window).\n\
             \n\
             {fkeys}\n\
             \n\
             Insert  Insert / overwrite mode\n\
             Shift+Insert  Insert line\n\
             Shift+Delete  Delete line\n\
             Tab  Next tab stop\n\
             Shift+Tab  Set tab stop at cursor\n\
             CONTROL+Tab  Clear tab stop at cursor\n\
             \n",
            self.spec.title.to_uppercase()
        );
        for l in self.spec.help {
            s.push_str(l);
            s.push('\n');
        }
        s
    }
}

/// The help text's entries: a line with a key and text (split at the
/// first two spaces), or plain text. A line that starts with spaces
/// continues the entry before it, and plain lines one after another make
/// one paragraph; a blank line ends it. The source's own line breaks are
/// only for the source's sake: the display wraps to its width.
fn join_help_lines(text: &str) -> Vec<(Option<String>, String)> {
    let mut out: Vec<(Option<String>, String)> = Vec::new();
    for l in text.lines() {
        let entry = match l.find("  ") {
            Some(i) => (Some(l[..i].trim().to_string()), l[i..].trim().to_string()),
            None => (None, l.trim().to_string()),
        };
        let joins = match (&entry, out.last()) {
            // Continuation of a keyed entry.
            ((Some(k), _), Some((Some(_), _))) if k.is_empty() => true,
            // The next line of a plain paragraph.
            ((None, t), Some((None, last))) => !t.is_empty() && !last.is_empty(),
            _ => false,
        };
        if joins {
            if let Some((_, last)) = out.last_mut() {
                last.push(' ');
                last.push_str(&entry.1);
            }
        } else {
            out.push(entry);
        }
    }
    out
}

/// Break `text` into rows no wider than `max_w` pixels, at spaces (a word
/// wider than that gets a row to itself).
fn wrap_words(font: &mut UiFont, text: &str, max_w: i32) -> Vec<String> {
    let mut rows = vec![String::new()];
    for word in text.split_whitespace() {
        let row = rows.last_mut().unwrap();
        if row.is_empty() {
            row.push_str(word);
            continue;
        }
        let candidate = format!("{row} {word}");
        if font.measure(&candidate) <= max_w {
            *row = candidate;
        } else {
            rows.push(word.to_string());
        }
    }
    rows
}

/// Word-wrap text to `max_w` pixels, keeping each line's indentation.
fn wrap_text(font: &mut UiFont, text: &str, max_w: i32) -> Vec<(Option<String>, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let indent: String = line.chars().take_while(|c| *c == ' ').collect();
        let mut cur = indent.clone();
        for word in line.split_whitespace() {
            let candidate = if cur.trim().is_empty() {
                format!("{indent}{word}")
            } else {
                format!("{cur} {word}")
            };
            if font.measure(&candidate) > max_w && !cur.trim().is_empty() {
                out.push((None, std::mem::replace(&mut cur, format!("{indent}{word}"))));
            } else {
                cur = candidate;
            }
        }
        out.push((None, cur));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::join_help_lines;

    #[test]
    fn help_lines_join_into_entries_and_paragraphs() {
        let e = join_help_lines(
            "Esc then key  Insert the key's code\n\
             \x20             instead of acting\n\
             F1  Help\n\
             \n\
             One plain line\n\
             and its second.\n\
             \n\
             Another.",
        );
        assert_eq!(
            e,
            vec![
                (
                    Some("Esc then key".to_string()),
                    "Insert the key's code instead of acting".to_string()
                ),
                (Some("F1".to_string()), "Help".to_string()),
                (None, String::new()),
                (None, "One plain line and its second.".to_string()),
                (None, String::new()),
                (None, "Another.".to_string()),
            ]
        );
    }
}
