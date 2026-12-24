use super::{
    Receipt,
    screen::*,
    ship,
    view::{Filter, View},
};
use crate::{clean, size};
use unicode_width::UnicodeWidthChar;

pub(super) struct Layout {
    pad: usize,
    first: usize,
    footer: usize,
    pub page: usize,
}

impl Layout {
    pub fn new(w: usize, h: usize) -> Self {
        let wide = w >= 58 && h >= 16;
        let pad = if wide { 3 } else { 1 };
        let first = if wide { 8 } else { 5 };
        let footer = h.saturating_sub(ship::height(w, h) + 1);
        let page = footer.saturating_sub(first).max(1);
        Self {
            pad,
            first,
            footer,
            page,
        }
    }
}

fn amount(n: i64, signed: bool, bytes: bool) -> String {
    if !bytes {
        return size(n, signed);
    }
    if signed && n > 0 {
        format!("+{n} B")
    } else {
        format!("{n} B")
    }
}

impl Screen {
    pub fn paint(&mut self, r: &Receipt, v: &View) {
        self.clear();
        let (w, h) = (self.w, self.h);
        if !super::fits(w, h) {
            self.draw(0, 0, ICE, "Resize  ·  q quit");
            return;
        }
        if v.help {
            self.help();
            return;
        }
        let layout = Layout::new(w, h);
        let pad = layout.pad;
        let inner = w - 2 * pad;
        let wide = layout.first == 8;
        let status = if r.code == 0 {
            "OK".to_string()
        } else {
            format!("EXIT {}", r.code)
        };
        let top = usize::from(wide);
        self.draw(pad, top, FOAM, "AFTERMATH");
        self.put(
            pad + 10,
            top,
            TEXT,
            inner.saturating_sub(11 + status.len()),
            &format!("/  {}", r.name),
        );
        self.draw(
            w - pad - status.len(),
            top,
            if r.code == 0 { FOAM } else { RUST },
            &status,
        );
        let net = r
            .changes
            .map(|d| amount(d.net, true, v.bytes))
            .unwrap_or_else(|| "n/a".into());
        let rss = r
            .peak
            .map(|n| amount(n, false, v.bytes))
            .unwrap_or_else(|| "—".into());
        let elapsed = format!("{:.3}s", r.elapsed.as_secs_f64());
        let counts = r.changes.map_or_else(
            || crate::format::error_count(r.errors),
            |d| format!("{} created   {} removed", d.created, d.removed),
        );
        if wide {
            self.rule(2, pad);
            let disk_width = (inner / 3).max(net.len() + 1);
            let rss_width = (inner / 3).max(rss.len() + 1);
            for (x, (label, value)) in [pad, pad + disk_width, pad + disk_width + rss_width]
                .into_iter()
                .zip([
                    ("DISK CHANGE", net),
                    ("PEAK RSS", rss),
                    ("ELAPSED", elapsed),
                ])
            {
                self.draw(x, 3, MUTE, label);
                self.put(
                    x,
                    4,
                    if x == pad { GOLD } else { TEXT },
                    self.w - pad - x,
                    &value,
                );
            }
            self.rule(5, pad);
            self.put(pad, 6, ICE, inner, &counts);
        } else {
            self.put(pad, 1, GOLD, inner, &format!("Disk {net}"));
            self.put(pad, 2, ICE, inner, &format!("RSS {rss}  {elapsed}"));
            self.put(pad, 3, MUTE, inner, &counts);
        }
        let count = v.rows.len();
        if count == 0 {
            self.empty(r, v, &layout);
            self.sail(v.tick);
            return;
        }
        let position = format!("{} / {}", v.index + 1, count);
        let label = if wide {
            format!("PATHS    {}   ·   By {}", v.filter_label(), v.sort_label())
        } else {
            format!("{} · {}", v.filter_label(), v.sort_label())
        };
        let row = layout.first - 1;
        self.put(
            pad,
            row,
            MUTE,
            inner.saturating_sub(position.len() + 1),
            &label,
        );
        self.draw(
            (w - pad).saturating_sub(position.len()),
            row,
            MUTE,
            &position,
        );
        self.table(r, v, &layout);
        self.controls(v, pad);
        self.sail(v.tick);
    }

    fn empty(&mut self, r: &Receipt, v: &View, layout: &Layout) {
        let width = self.w - 2 * layout.pad;
        let filtered = r.changes.is_some_and(|d| !d.groups.is_empty());
        let (title, hint, compact) = match r.changes {
            None => (
                "Disk scan incomplete",
                "Check --root and permissions, or skip a path with --exclude.",
                "Check --root and access.",
            ),
            Some(_) if filtered && matches!(v.filter, Filter::Growth) => (
                "No matches for growth",
                "Press f to show shrinking paths.",
                "f shows shrinking paths",
            ),
            Some(_) if filtered => (
                "No matches for shrinkage",
                "Press f to show all paths.",
                "f shows all paths",
            ),
            Some(d) if d.created > 0 || d.removed > 0 => (
                "Paths changed",
                "Each group kept the same allocated size.",
                "Same space per group.",
            ),
            Some(_) => (
                "No disk size changes",
                "No paths added or removed. File contents may still have changed.",
                "No paths added or removed.",
            ),
        };
        let row = layout.first - 1;
        self.put(
            layout.pad,
            row,
            if r.changes.is_none() { RUST } else { FOAM },
            width,
            title,
        );
        let mut y = row + 1;
        if let Some(detail) = r.scan_detail {
            self.put(layout.pad, y, TEXT, width, &shorten(detail, width));
            y += 1;
        }
        if y < layout.footer {
            self.put(
                layout.pad,
                y,
                MUTE,
                width,
                if hint.len() <= width { hint } else { compact },
            );
        }
        let keys = if filtered {
            "f filter  ? help  q quit"
        } else {
            "? help  q quit"
        };
        self.put(layout.pad, self.h - 1, MUTE, width, keys);
    }

    fn table(&mut self, r: &Receipt, v: &View, l: &Layout) {
        let pad = l.pad;
        let inner = self.w - 2 * pad;
        let groups = r.changes.map_or(&[][..], |d| d.groups.as_slice());
        let id = v.rows[v.index];
        // Center the selection while scrolling, clamping the first and last pages.
        let first = v
            .index
            .saturating_sub(l.page / 2)
            .min(v.rows.len().saturating_sub(l.page));
        let amount_width = if v.bytes {
            (v.max.to_string().len() + 3).max(11)
        } else {
            11
        };
        for (row, &i) in v.rows.iter().enumerate().skip(first).take(l.page) {
            let (path, n) = &groups[i];
            let y = l.first + row - first;
            let ink = if *n > 0 { RUST } else { FOAM };
            let selected = row == v.index;
            if selected {
                self.background(ACTIVE);
                self.draw(pad, y, FOAM, &" ".repeat(inner));
                self.draw(pad, y, FOAM, "›");
            }
            self.draw(
                pad + 2,
                y,
                ink,
                &format!("{:>amount_width$}", amount(*n, true, v.bytes)),
            );
            let mut x = pad + 4 + amount_width;
            if self.w >= 58 {
                let len = (inner / 3).min(48);
                let fill =
                    (len as f64 * n.unsigned_abs() as f64 / v.max.max(1) as f64).ceil() as usize;
                self.draw(x, y, if selected { SEA } else { LINE }, &"─".repeat(len));
                self.draw(x, y, ink, &"━".repeat(fill.min(len)));
                x += len + 2;
            }
            let width = self.w - pad - x;
            self.put(
                x,
                y,
                if selected { TEXT } else { ICE },
                width,
                &shorten(&clean(path), width),
            );
            self.background(BG);
        }
        if ship::tall(self.w, self.h) {
            let (path, n) = &groups[id];
            let width = self.w - ship::SHIP_WIDTH - pad - 1;
            self.draw(pad, l.footer, LINE, &"─".repeat(width));
            self.draw(pad, l.footer + 1, MUTE, "SELECTED PATH");
            let mut rest = clean(path);
            for dy in 2..6 {
                if rest.is_empty() {
                    break;
                }
                if dy == 5 {
                    rest = shorten(&rest, width)
                }
                self.put(pad, l.footer + dy, TEXT, width, &rest);
                let mut used = 0;
                let prefix = rest
                    .chars()
                    .take_while(|c| {
                        used += c.width().unwrap_or(0);
                        used <= width
                    })
                    .map(char::len_utf8)
                    .sum::<usize>();
                rest.drain(..prefix);
            }
            let bytes = format!("{n:+} bytes");
            self.put(
                pad,
                l.footer + 6,
                if *n > 0 { RUST } else { FOAM },
                width,
                &bytes,
            );
        }
    }

    fn controls(&mut self, v: &View, pad: usize) {
        let keys = if self.w >= 72 {
            format!(
                "↑↓ move  f filter  s sort  b {}  space {}  ? help  q quit",
                if v.bytes { "units" } else { "bytes" },
                if v.paused { "play" } else { "pause" }
            )
        } else if self.w >= 48 {
            "↑↓ move   f filter   s sort   ? help   q quit".to_owned()
        } else {
            "↑↓ move   ? help   q quit".to_owned()
        };
        self.put(pad, self.h - 1, MUTE, self.w - pad * 2, &keys);
    }

    fn help(&mut self) {
        let x = (self.w.saturating_sub(42) / 2).max(1);
        let y = self.h.saturating_sub(12) / 2;
        self.draw(x, y, FOAM, "AFTERMATH  /  KEYS");
        for (i, (keys, action)) in [
            ("↑↓  j/k", "Select path"),
            ("PgUp/Dn", "Page"),
            ("g  Home", "First"),
            ("G  End", "Last"),
            ("f", "Cycle filters"),
            ("s", "Sort size/path"),
            ("b", "Toggle bytes"),
            ("Space", "Toggle motion"),
            ("?", "Back to receipt"),
            ("q Esc ↵", "Return to shell"),
        ]
        .into_iter()
        .enumerate()
        {
            let row = y + self.h.min(12) - 10 + i;
            self.draw(x, row, GOLD, keys);
            self.draw(x + 10, row, ICE, action);
        }
    }
}
