//! Terminal reads can contain a fraction of a key, or a whole burst of keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Key {
    Exit,
    Help,
    Motion,
    Bytes,
    Filter,
    Sort,
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
}

#[derive(Default)]
pub(super) struct Decoder {
    escape: Vec<u8>,
}

impl Decoder {
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Key> {
        use Key::*;
        let mut keys = Vec::new();
        // Esc alone is indistinguishable from the start of a cursor sequence
        // until another byte arrives, or a poll times out.
        if bytes.is_empty() {
            if self.escape == b"\x1b" {
                keys.push(Exit);
            }
            self.escape.clear();
        }
        for &byte in bytes {
            if !self.escape.is_empty() {
                self.escape.push(byte);
                if (self.escape.len() == 2 && matches!(byte, b'[' | b'O'))
                    || (self.escape.len() < 24 && (0x20..=0x3f).contains(&byte))
                {
                    continue;
                }
                let key = match self.escape.as_slice() {
                    b"\x1b[A" | b"\x1bOA" => Some(Up),
                    b"\x1b[B" | b"\x1bOB" => Some(Down),
                    b"\x1b[5~" => Some(PageUp),
                    b"\x1b[6~" => Some(PageDown),
                    b"\x1b[H" | b"\x1bOH" | b"\x1b[1~" | b"\x1b[7~" => Some(First),
                    b"\x1b[F" | b"\x1bOF" | b"\x1b[4~" | b"\x1b[8~" => Some(Last),
                    _ => None,
                };
                self.escape.clear();
                keys.extend(key);
                continue;
            }
            keys.push(match byte {
                b'q' | 4 => Exit,
                b'?' => Help,
                b' ' => Motion,
                b'f' => Filter,
                b's' => Sort,
                b'b' => Bytes,
                b'k' => Up,
                b'j' => Down,
                b'g' => First,
                b'G' => Last,
                27 => {
                    self.escape.push(byte);
                    continue;
                }
                _ => continue,
            })
        }
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::{Decoder, Key::*};
    #[test]
    fn enter_does_not_dismiss_the_receipt() {
        let mut input = Decoder::default();
        assert!(input.feed(b"\r\n").is_empty());
        assert_eq!(input.feed(b"\rj\nq"), [Down, Exit]);
    }

    #[test]
    fn splits_and_bursts() {
        let mut input = Decoder::default();
        assert_eq!(input.feed(b"jj\x1b["), [Down, Down]);
        assert_eq!(input.feed(b"A\x1b[6~fG"), [Up, PageDown, Filter, Last]);
        assert!(input.feed(b"\x1b").is_empty());
        assert_eq!(input.feed(b""), [Exit]);
    }
}
