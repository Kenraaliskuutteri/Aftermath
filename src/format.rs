use std::path::Path;

pub fn error_count(errors: usize) -> String {
    format!("{errors} scan error{}", if errors == 1 { "" } else { "s" })
}

pub fn size(n: i64, signed: bool) -> String {
    let mut value = n.unsigned_abs() as f64;
    let mut unit = "B";
    for next in ["KiB", "MiB", "GiB", "TiB", "PiB"] {
        if value < 1024.0 {
            break;
        }
        unit = next;
        value /= 1024.0;
    }
    let sign = if n < 0 {
        "-"
    } else if signed && n > 0 {
        "+"
    } else {
        ""
    };
    if unit == "B" {
        format!("{sign}{value:.0} B")
    } else {
        format!("{sign}{value:.1} {unit}")
    }
}

pub fn clean(path: &Path) -> String {
    let mut result = String::new();
    for c in path.to_string_lossy().chars() {
        if c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            result.extend(c.escape_default());
        } else {
            result.push(c);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn units_and_signs() {
        assert_eq!(size(0, true), "0 B");
        assert_eq!(size(-1024, true), "-1.0 KiB");
        assert_eq!(size(3 << 20, true), "+3.0 MiB");
        assert_eq!(size(1536, false), "1.5 KiB");
    }
    #[test]
    fn filenames_cannot_reposition_terminal_cursor() {
        let text = clean(Path::new("a\x1b[2J\n\u{202e}test"));
        assert!(!text.contains(['\x1b', '\n', '\u{202e}']));
        assert!(text.contains("test"));
    }
}
