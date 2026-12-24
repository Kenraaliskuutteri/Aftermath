//! The corner is repainted independently so animation never reflows a long table.
use super::screen::*;

pub(super) const SHIP_WIDTH: usize = 36;
pub(super) fn tall(w: usize, h: usize) -> bool {
    w >= 58 && h >= 21
}
pub(super) fn height(w: usize, h: usize) -> usize {
    if tall(w, h) { 8 } else { 4 }
}

impl Screen {
    pub fn sail(&mut self, t: usize) {
        let (w, h) = (self.w, self.h);
        if !super::fits(w, h) {
            return;
        }
        let sea = h - 2;
        let left = w.saturating_sub(SHIP_WIDTH);
        let clear = " ".repeat(w - left);
        for y in h - 1 - height(w, h)..=sea {
            self.draw(left, y, LINE, &clear);
        }
        let blink = t % 31 == 30;
        let drift = [0, 1, 2, 1][(t / 5) % 4];
        if tall(w, h) {
            let x = left + 1 + drift;
            let deck = sea - 2 - (t / 5) % 2;
            let smoke = ["·  °", " ° ·", "  ◦ ", " · °"];
            self.draw(x, deck - 4, MUTE, smoke[(t / 2) % 4]);
            self.draw(x + 3, deck - 3, RUST, "▟▙");
            self.draw(x + 1, deck - 2, ICE, "▟▀▀▀▀▙");
            self.draw(x + 1, deck - 1, ICE, "█▪▪▪▪█");
            // A pair of pincers, a broad orange shell and a blinking face.
            self.draw(
                x + 10,
                deck - 4,
                RUST,
                if t % 12 < 6 {
                    "▙▟             ▙▟"
                } else {
                    "▙▟             ▚▞"
                },
            );
            self.draw(x + 10, deck - 3, RUST, "╰╮  ▄███████▄  ╭╯");
            self.draw(x + 11, deck - 2, RUST, "╰━█         █━╯");
            self.draw(
                x + 14,
                deck - 2,
                GOLD,
                if blink {
                    "  ─ ◡ ─  "
                } else {
                    "  ● ◡ ●  "
                },
            );
            self.draw(x + 11, deck - 1, RUST, "╱╱▀▀███████▀▀╲╲");
            for (i, ink) in [SEA, GOLD, RUST, FOAM, SEA].into_iter().enumerate() {
                self.draw(x + 1 + i * 6, deck, ink, "▥▥▥▥▥");
            }
            self.draw(x, deck + 1, ICE, "╲━━━━━━━━━━ C A R G O ━━━━━━━━╱");
            if deck + 2 < sea {
                self.draw(x + 2, deck + 2, SEA, "▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀");
            }
        } else {
            let x = w - 24 + drift;
            self.draw(
                x + 6,
                sea - 3,
                RUST,
                if blink { "V(-‿-)V" } else { "V(•‿•)V" },
            );
            self.draw(x + 2, sea - 2, GOLD, "▟▙ ▥▥▥ ▥▥▥ ▥▥▥");
            self.draw(x + 1, sea - 1, ICE, "╲━━━ CARGO ━━━━╱");
        }
        let waves = ['~', '≈', ' ', '·', ' ', '≈', '~', ' '];
        let water: String = (0..w - left)
            .map(|i| waves[(i + t) % waves.len()])
            .collect();
        self.draw(left, sea, FOAM, &water);
    }
}
