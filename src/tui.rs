//! Interactive receipt. The child has exited before we take over the terminal.
mod input;
mod layout;
mod screen;
mod ship;
mod terminal;
mod view;

use crate::scan::Changes;
use input::Decoder;
use layout::Layout;
use screen::Screen;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;
use terminal::{Terminal, dimensions};
use view::View;

pub struct Receipt<'a> {
    pub name: &'a str,
    pub code: i32,
    pub elapsed: Duration,
    pub peak: Option<i64>,
    pub changes: Option<&'a Changes>,
    pub errors: usize,
    pub scan_detail: Option<&'a str>,
}

fn fits(w: usize, h: usize) -> bool {
    w >= 28 && h >= 11
}

pub fn interactive() -> bool {
    io::stdin().is_terminal()
        && io::stdout().is_terminal()
        && io::stderr().is_terminal()
        && std::env::var("TERM").is_ok_and(|t| !t.is_empty() && t != "dumb")
        && dimensions().is_ok_and(|(w, h)| fits(w, h))
}

pub fn show(receipt: &Receipt, color: bool) -> io::Result<()> {
    let groups = receipt.changes.map_or(&[][..], |d| d.groups.as_slice());
    let mut view = View::new(groups);
    let mut input = Decoder::default();
    let mut screen = Screen {
        color,
        ..Default::default()
    };
    let term = Terminal::enter()?;
    let mut dirty = true;
    while !term.stopped() {
        let (w, h) = dimensions()?;
        if dirty || (w, h) != (screen.w, screen.h) {
            screen.w = w;
            screen.h = h;
            screen.paint(receipt, &view);
            dirty = false;
        } else if !view.paused && !view.help {
            screen.sail(view.tick);
        }
        if !screen.out.is_empty() {
            io::stderr().write_all(screen.out.as_bytes())?;
            screen.out.clear();
        }
        let mut buf = [0; 64];
        let n = term.input(&mut buf)?;
        let page = Layout::new(w, h).page;
        for key in input.feed(&buf[..n]) {
            if view.apply(key, groups, page) {
                return Ok(());
            }
            dirty = true;
        }
        if n == 0 && !view.paused && !view.help {
            view.tick = view.tick.wrapping_add(1);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
