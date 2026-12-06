//! Small modal dialogs drawn inside the window (About, "Save changes?").
//!
//! These replace the OS message boxes, which block the event loop: while
//! blocked, the window can't answer the desktop's "are you alive?" checks
//! and GNOME reports the program as not responding.

use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{BlendMode, Canvas};
use sdl2::video::Window;

use crate::menu::THEME;
use crate::ui_font::{BOLD, UiFont};

/// What to do after the unsaved changes have been dealt with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    New,
    Open,
    /// File > Open from Image: show the page.
    OpenFromImage,
    Import,
    /// Open the file that was dropped on the window (`App::dropped`).
    OpenDropped,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    About,
    /// A message with an OK button, e.g. why a save couldn't be done.
    Notice,
    /// "Save changes?" before doing something that discards the document.
    SaveChanges(After),
    /// Choose a format to read the current file in; the buttons are the
    /// formats' names, then Cancel.
    ReopenAs,
    /// The save has something to warn about: Save Anyway / Cancel.
    SaveWarning,
    /// Choose the format to save in; the buttons are the formats' names,
    /// then Cancel.
    SaveAsFormat,
    /// Export as text: 0 = Atari font, 1 = standard Unicode, 2 = ASCII,
    /// 3 = Cancel.
    Export,
    /// Characters won't export exactly: Export Anyway / Cancel.
    ExportLossy(crate::app::ExportKind),
    /// After Import: Convert to capitals / Leave As Is.
    ImportCase,
    /// Another program changed the file: Reload / Keep Mine.
    ChangedOnDisk,
    /// Saving over a file another program changed: Save Anyway / Cancel.
    OverwriteChanged,
    /// The name is already in the disk image: Replace / Cancel.
    ReplaceInImage,
    /// Sample files in the folder differ from the program's: Replace All /
    /// Keep Mine (copy only the missing ones) / Cancel.
    ReplaceSamples,
}

pub struct Dialog {
    pub purpose: Purpose,
    pub title: String,
    pub text: String,
    pub buttons: Vec<&'static str>,
    /// The highlighted button (Enter chooses it).
    pub focus: usize,
    /// The button Esc chooses.
    pub cancel: usize,
    /// Where the buttons were last drawn.
    pub button_rects: Vec<Rect>,
}

impl Dialog {
    pub fn about(title: &str, text: &str) -> Self {
        Self {
            purpose: Purpose::About,
            title: format!("About {title}"),
            text: text.into(),
            buttons: vec!["OK"],
            focus: 0,
            cancel: 0,
            button_rects: Vec::new(),
        }
    }

    /// A message with an OK button.
    pub fn notice(title: &str, text: &str) -> Self {
        Self {
            purpose: Purpose::Notice,
            title: title.into(),
            text: text.into(),
            buttons: vec!["OK"],
            focus: 0,
            cancel: 0,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Replace, 1 = Cancel.
    pub fn replace_in_image(name: &str, image: &str) -> Self {
        Self {
            purpose: Purpose::ReplaceInImage,
            title: "Replace file?".into(),
            text: format!("{name} exists in {image}.\nDo you want to replace it?"),
            buttons: vec!["Replace", "Cancel"],
            focus: 1,
            cancel: 1,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Replace All, 1 = Keep Mine, 2 = Cancel. `names` are
    /// the files that differ.
    pub fn replace_samples(folder: &str, names: &[String]) -> Self {
        const SHOWN: usize = 6;
        let mut list = names
            .iter()
            .take(SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        if names.len() > SHOWN {
            list.push_str(&format!("\nand {} more", names.len() - SHOWN));
        }
        Self {
            purpose: Purpose::ReplaceSamples,
            title: "Replace samples?".into(),
            text: format!(
                "These files in {folder} differ from the samples:\n{list}\n\nReplace them? Keep Mine copies only the missing files."
            ),
            buttons: vec!["Replace All", "Keep Mine", "Cancel"],
            focus: 2,
            cancel: 2,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Reload, 1 = Keep Mine.
    pub fn changed_on_disk(file_name: &str) -> Self {
        Self {
            purpose: Purpose::ChangedOnDisk,
            title: "File changed".into(),
            text: format!(
                "\"{file_name}\" was changed by another program.\n\
                 Reload it, losing your unsaved changes here,\n\
                 or keep your version?"
            ),
            buttons: vec!["Reload", "Keep Mine"],
            focus: 1,
            cancel: 1,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Save Anyway, 1 = Cancel.
    pub fn overwrite_changed(file_name: &str) -> Self {
        Self {
            purpose: Purpose::OverwriteChanged,
            title: "File changed".into(),
            text: format!(
                "\"{file_name}\" was changed by another program since\n\
                 it was opened here. Saving replaces that version."
            ),
            buttons: vec!["Save Anyway", "Cancel"],
            focus: 1,
            cancel: 1,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Save, 1 = Don't Save, 2 = Cancel.
    pub fn save_changes(file_name: &str, after: After) -> Self {
        Self {
            purpose: Purpose::SaveChanges(after),
            title: "Unsaved changes".into(),
            text: format!("Save changes to {file_name}?"),
            buttons: vec!["Save", "Don't Save", "Cancel"],
            focus: 0,
            cancel: 2,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: one per format name, then Cancel.
    pub fn reopen_as(file_name: &str, formats: Vec<&'static str>, current: usize) -> Self {
        let cancel = formats.len();
        let mut buttons = formats;
        buttons.push("Cancel");
        Self {
            purpose: Purpose::ReopenAs,
            title: "Reopen As".into(),
            text: format!("Read {file_name} as:"),
            buttons,
            focus: current,
            cancel,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Save Anyway, 1 = Cancel.
    pub fn save_warning(format: &str, warning: &str) -> Self {
        Self {
            purpose: Purpose::SaveWarning,
            title: format!("Saving as {format}"),
            text: warning.into(),
            buttons: vec!["Save Anyway", "Cancel"],
            focus: 1,
            cancel: 1,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: one per format name, then Cancel.
    pub fn save_as_format(file_name: &str, formats: Vec<&'static str>) -> Self {
        let cancel = formats.len();
        let mut buttons = formats;
        buttons.push("Cancel");
        Self {
            purpose: Purpose::SaveAsFormat,
            title: "Save As".into(),
            text: format!("Save {file_name} as:"),
            buttons,
            focus: 0,
            cancel,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Atari font, 1 = Standard, 2 = ASCII, 3 = Cancel.
    pub fn export(file_name: &str) -> Self {
        Self {
            purpose: Purpose::Export,
            title: "Export".into(),
            text: format!(
                "Export \"{file_name}\" as PC text:\n\
                 \n\
                 {BOLD}Atari Font{BOLD}: UTF-8 for the EightBit Atari font;\n\
                 every character exact.\n\
                 {BOLD}Standard{BOLD}: UTF-8 with ordinary Unicode symbols,\n\
                 for any font. Most inverse characters can't be\n\
                 shown and export as normal ones.\n\
                 {BOLD}ASCII{BOLD}: plain text, other characters as {{tags}}\n\
                 such as {{CLEAR}}, {{CTRL-A}} and {{INV}}...{{/INV}}.\n\
                 \n\
                 File > Import reads all three back."
            ),
            buttons: vec!["Atari Font", "Standard", "ASCII", "Cancel"],
            focus: 0,
            cancel: 3,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Export Anyway, 1 = Cancel.
    pub fn export_lossy(kind: crate::app::ExportKind, lost: usize) -> Self {
        let what = if lost == 1 {
            "1 character has".to_string()
        } else {
            format!("{lost} characters have")
        };
        Self {
            purpose: Purpose::ExportLossy(kind),
            title: "Export".into(),
            text: format!(
                "{what} no standard Unicode equivalent\n\
                 (inverse video) and will be exported as normal characters.\n\
                 Exporting in Atari font or ASCII keeps them."
            ),
            buttons: vec!["Export Anyway", "Cancel"],
            focus: 1,
            cancel: 1,
            button_rects: Vec::new(),
        }
    }

    /// Buttons: 0 = Convert, 1 = Leave As Is.
    pub fn import_case(file_name: &str, offer: &retro_core::CaseOffer) -> Self {
        let lines = if offer.changed == 1 {
            "1 line".to_string()
        } else {
            format!("{} lines", offer.changed)
        };
        Self {
            purpose: Purpose::ImportCase,
            title: "Import".into(),
            text: format!(
                "{file_name} looks like {} with lower case\n\
                 in {lines}. Convert it to capitals?\n\
                 {} are left as they are.",
                offer.what, offer.kept
            ),
            buttons: vec!["Convert", "Leave As Is"],
            focus: 0,
            cancel: 1,
            button_rects: Vec::new(),
        }
    }

    pub fn button_at(&self, x: i32, y: i32) -> Option<usize> {
        self.button_rects
            .iter()
            .position(|r| r.contains_point((x, y)))
    }

    /// Draw the dialog centred in a `width` x `height` window.
    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        font: &mut UiFont,
        (width, height): (u32, u32),
        pad: i32,
    ) {
        let t = &THEME;
        // Dim everything behind the dialog.
        canvas.set_blend_mode(BlendMode::BLEND);
        canvas.set_draw_color(Color::RGBA(0, 0, 0, 90));
        let _ = canvas.fill_rect(None);
        canvas.set_blend_mode(BlendMode::NONE);

        let lh = font.line_height();
        // Long lines wrap, so a dialog is never wider than the window.
        let max_w = (width as i32 - pad * 16).max(lh * 8);
        let lines = wrap(font, &self.text, max_w);
        let button_w: Vec<i32> = self
            .buttons
            .iter()
            .map(|b| (font.measure(b) + pad * 4).max(pad * 14))
            .collect();
        let buttons_total: i32 =
            button_w.iter().sum::<i32>() + pad * 2 * (button_w.len() as i32 - 1);
        let title_w = font.measure(&self.title);
        let text_w = lines
            .iter()
            .map(|l| font.measure_marked(l))
            .max()
            .unwrap_or(0)
            .max(title_w);
        let title_h = lh + pad * 2;
        let button_h = lh + pad * 2;
        // Buttons in a row, or stacked in a column if a row won't fit.
        let stacked = buttons_total + pad * 8 > width as i32;
        let widest = button_w.iter().copied().max().unwrap_or(0);
        let n = button_w.len() as i32;
        let (buttons_w, buttons_h) = if stacked {
            (widest, n * button_h + (n - 1) * pad)
        } else {
            (buttons_total, button_h)
        };
        let w = text_w.max(buttons_w) + pad * 8;
        let h = title_h + pad * 3 + lines.len() as i32 * lh + pad * 4 + buttons_h + pad * 3;
        let x = (width as i32 - w) / 2;
        let y = (height as i32 - h) / 2;

        // Box with a title strip.
        let frame = Rect::new(x, y, w as u32, h as u32);
        canvas.set_draw_color(Color::RGB(0xFF, 0xFF, 0xFF));
        let _ = canvas.fill_rect(frame);
        canvas.set_draw_color(t.bar);
        let _ = canvas.fill_rect(Rect::new(x, y, w as u32, title_h as u32));
        canvas.set_draw_color(t.border);
        let _ = canvas.draw_line((x, y + title_h), (x + w - 1, y + title_h));
        let _ = canvas.draw_rect(frame);
        font.draw(canvas, x + pad * 4, y + pad, &self.title, t.text);

        let mut ty = y + title_h + pad * 3;
        for l in &lines {
            font.draw_marked(canvas, x + pad * 4, ty, l, t.text);
            ty += lh;
        }

        // Buttons, right-aligned (or a centred column).
        let mut by = y + h - pad * 3 - buttons_h;
        let mut bx = x + w - pad * 4 - buttons_total;
        self.button_rects.clear();
        for (i, label) in self.buttons.iter().enumerate() {
            let bw = if stacked { widest } else { button_w[i] };
            if stacked {
                bx = x + (w - widest) / 2;
            }
            let r = Rect::new(bx, by, bw as u32, button_h as u32);
            let focused = i == self.focus;
            canvas.set_draw_color(if focused { t.highlight } else { t.bar });
            let _ = canvas.fill_rect(r);
            canvas.set_draw_color(if focused { t.highlight } else { t.border });
            let _ = canvas.draw_rect(r);
            let lw = font.measure(label);
            let color = if focused { t.highlight_text } else { t.text };
            font.draw(canvas, bx + (bw - lw) / 2, by + pad, label, color);
            self.button_rects.push(r);
            if stacked {
                by += button_h + pad;
            } else {
                bx += bw + pad * 2;
            }
        }
    }
}

/// `text`'s lines, each wrapped at spaces to fit `max_w` pixels (a word
/// wider than that is broken); a wrapped line's continuation keeps its
/// indent. Lines that fit are left exactly as they are.
fn wrap(font: &mut UiFont, text: &str, max_w: i32) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        if font.measure_marked(line) <= max_w {
            out.push(line.to_string());
            continue;
        }
        let indent: String = line.chars().take_while(|&c| c == ' ').collect();
        let mut cur = String::new();
        for word in line.split_whitespace() {
            let candidate = if cur.is_empty() {
                format!("{indent}{word}")
            } else {
                format!("{cur} {word}")
            };
            if !cur.is_empty() && font.measure_marked(&candidate) > max_w {
                out.push(std::mem::take(&mut cur));
                cur = format!("{indent}{word}");
            } else {
                cur = candidate;
            }
            // A word wider than the dialog (a long path) is broken.
            while font.measure_marked(&cur) > max_w && !cur.trim_start().contains(' ') {
                let mut cut = cur.chars().count().saturating_sub(1);
                while cut > 1
                    && font.measure_marked(&cur.chars().take(cut).collect::<String>()) > max_w
                {
                    cut -= 1;
                }
                let rest: String = cur.chars().skip(cut).collect();
                out.push(cur.chars().take(cut).collect());
                cur = format!("{indent}{rest}");
            }
        }
        out.push(cur);
    }
    out
}

/// Editor line numbers for a message: the first eight, then "...".
fn list_lines(v: &[usize]) -> String {
    let shown: Vec<String> = v.iter().take(8).map(|n| n.to_string()).collect();
    let more = if v.len() > 8 { ", ..." } else { "" };
    format!("{}{more}", shown.join(", "))
}

/// The save warning's text: "This file contains:" and a bullet for each
/// kind of problem, with the editor lines it's on. `syntax` are the lines
/// that will be saved as ERROR- lines (as `(number, editor index)`);
/// `long` the editor lines (1-based) longer than `limit` characters.
/// `None` if there is nothing to warn about.
pub fn save_warning_text(syntax: &[(u32, usize)], long: &[usize], limit: usize) -> Option<String> {
    let mut items = Vec::new();
    if !syntax.is_empty() {
        let lines: Vec<usize> = syntax.iter().map(|&(_, i)| i + 1).collect();
        items.push(format!(
            "Syntax errors on lines {} (saved as ERROR- lines)",
            list_lines(&lines)
        ));
    }
    if !long.is_empty() {
        items.push(format!(
            "Lines longer than {limit} characters on lines {} (the computer can't \
             type them in; abbreviating keywords, such as PR. for PRINT, shortens them)",
            list_lines(long)
        ));
    }
    if items.is_empty() {
        return None;
    }
    let bullets: Vec<String> = items.iter().map(|i| format!("- {i}")).collect();
    Some(format!("This file contains:\n{}", bullets.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_warning_lists_each_kind_of_problem() {
        assert_eq!(save_warning_text(&[], &[], 114), None);
        let t = save_warning_text(&[(10, 2), (30, 0)], &[], 114).unwrap();
        assert_eq!(
            t,
            "This file contains:\n- Syntax errors on lines 3, 1 (saved as ERROR- lines)"
        );
        let many: Vec<usize> = (1..=10).collect();
        let t = save_warning_text(&[(10, 2)], &many, 114).unwrap();
        assert!(
            t.contains("\n- Lines longer than 114 characters on lines 1, 2, 3, 4, 5, 6, 7, 8, ...")
        );
    }
}
