use crate::Receipt;
use serde_json::json;
use std::io::{self, Write};

pub(super) fn write(out: &mut impl Write, receipt: &Receipt) -> io::Result<()> {
    let u = &receipt.usage;
    let mut body = json!({
        "schema_version":1,
        "demo":receipt.demo,
        "program":receipt.name,
        "exit_code":u.code,
        "elapsed_ms":u.elapsed.as_millis(),
        "cpu_user_us":u.user.as_micros(),
        "cpu_system_us":u.system.as_micros(),
        "peak_rss_bytes":u.peak,
        "scan_errors":receipt.errors,
        "scan_ms":receipt.scan_time.as_millis(),
        "disk":null
    });
    if let Some(d) = &receipt.disk {
        body["disk"] = json!({
            "net_bytes":d.net,
            "created":d.created,
            "removed":d.removed,
            "changes":d.groups.iter().map(|(p,n)|json!({
                "path":p.to_string_lossy(),"bytes":n
            })).collect::<Vec<_>>()
        });
    }
    // A child is free to leave stderr without a trailing newline.
    writeln!(out, "\n{body}")
}
