mod json;
mod plain;

use crate::{Receipt, cli::Mode, tui};
use std::io::{self, IsTerminal};

pub fn display(receipt: &Receipt, mode: Mode) -> io::Result<()> {
    let stderr = io::stderr();
    if mode == Mode::Json {
        return json::write(&mut stderr.lock(), receipt);
    }
    let color = stderr.is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").is_ok_and(|t| !t.is_empty() && t != "dumb");
    if mode == Mode::Auto && tui::interactive() {
        let view = tui::Receipt {
            name: &receipt.name,
            code: receipt.usage.code,
            peak: receipt.usage.peak,
            elapsed: receipt.usage.elapsed,
            changes: receipt.disk.as_ref(),
            errors: receipt.errors,
            scan_detail: receipt.scan_detail.as_deref(),
        };
        // Scrollback is also the fallback if the terminal becomes unavailable.
        let _ = tui::show(&view, color);
    }
    plain::write(&mut stderr.lock(), receipt, color)
}
