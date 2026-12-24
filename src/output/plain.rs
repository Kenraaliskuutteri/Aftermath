use crate::{Receipt, clean, size};
use std::io::{self, Write};

pub(super) fn write(out: &mut impl Write, receipt: &Receipt, color: bool) -> io::Result<()> {
    let name = &receipt.name;
    let errors = receipt.errors;
    let crate::runner::Usage {
        code,
        peak,
        elapsed,
        ..
    } = receipt.usage;
    let (a, b, end) = if color {
        ("\x1b[1;36m", "\x1b[1;33m", "\x1b[0m")
    } else {
        ("", "", "")
    };
    let label = if code == 0 {
        "OK".to_string()
    } else {
        format!("EXIT {code}")
    };
    writeln!(
        out,
        "\n{a}AFTERMATH{end}  /  {name}  ·  {label}  ·  {:.3}s",
        elapsed.as_secs_f64()
    )?;
    if let Some(n) = peak {
        writeln!(out, "Peak RSS   {}", size(n, false))?;
    }
    let Some(d) = &receipt.disk else {
        writeln!(
            out,
            "Disk       unavailable ({})",
            crate::format::error_count(errors)
        )?;
        if let Some(detail) = &receipt.scan_detail {
            writeln!(out, "{detail}")?;
        }
        writeln!(
            out,
            "Check --root and permissions, or skip a path with --exclude."
        )?;
        return Ok(());
    };
    writeln!(
        out,
        "Disk       {b}{}{end}   ·   {} created   {} removed",
        size(d.net, true),
        d.created,
        d.removed
    )?;
    if d.groups.is_empty() && (d.created > 0 || d.removed > 0) {
        writeln!(
            out,
            "Paths changed, but allocated space stayed the same in each group."
        )?;
    }
    if let Some((_, max)) = d.groups.first() {
        writeln!(out)?;
        for (path, n) in d.groups.iter().take(8) {
            let width = (18.0 * n.abs() as f64 / max.abs() as f64).ceil() as usize;
            let ink = if *n > 0 { b } else { a };
            writeln!(
                out,
                "{ink}{:>12}  {:18}{end}  {}",
                size(*n, true),
                "━".repeat(width),
                clean(path)
            )?;
        }
        if d.groups.len() > 8 {
            writeln!(out, "              … {} more", d.groups.len() - 8)?;
        }
    }
    Ok(())
}
