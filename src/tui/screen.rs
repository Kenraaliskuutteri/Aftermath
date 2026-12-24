//! Buffer one paint pass before writing to the terminal. Coordinates are zero based.
use std::fmt::Write as _;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub(super) const ICE: u8 = 159;
pub(super) const MUTE: u8 = 110;
pub(super) const RUST: u8 = 209;
pub(super) const SEA: u8 = 38;
pub(super) const FOAM: u8 = 80;
pub(super) const GOLD: u8 = 221;
pub(super) const LINE: u8 = 24;
pub(super) const TEXT: u8 = 255;
pub(super) const BG: u8 = 234;
pub(super) const ACTIVE: u8 = 236;

#[derive(Default)]
pub(super) struct Screen {
    pub w: usize,
    pub h: usize,
    pub color: bool,
    pub out: String,
}

impl Screen {
    pub fn clear(&mut self) {
        self.background(BG);
        self.out.push_str("\x1b[2J");
    }

    pub fn background(&mut self, ink: u8) {
        if self.color {
            let _ = write!(self.out, "\x1b[48;5;{ink}m");
        }
    }

    pub fn put(&mut self, x: usize, y: usize, color: u8, limit: usize, text: &str) {
        if x >= self.w || y >= self.h {
            return;
        }
        let mut left = limit.min(self.w - x);
        let _ = write!(self.out, "\x1b[{};{}H", y + 1, x + 1);
        if self.color {
            let _ = write!(self.out, "\x1b[38;5;{color}m");
        }
        for c in text.chars() {
            let Some(width) = c.width() else { continue };
            if width > left {
                break;
            }
            self.out.push(c);
            left -= width;
        }
    }

    pub fn draw(&mut self, x: usize, y: usize, color: u8, text: &str) {
        self.put(x, y, color, self.w, text)
    }

    pub fn rule(&mut self, y: usize, pad: usize) {
        self.draw(pad, y, LINE, &"─".repeat(self.w - 2 * pad));
    }
}

// Show the basename even if its parent directories do not fit.
pub(super) fn shorten(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut remaining = width.saturating_sub(1);
    let mut start = text.len();
    for (i, c) in text.char_indices().rev() {
        let n = c.width().unwrap_or(0);
        if n > remaining {
            break;
        }
        remaining -= n;
        start = i;
    }
    format!("…{}", &text[start..])
}
