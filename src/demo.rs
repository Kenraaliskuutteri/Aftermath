use crate::{Receipt, runner::Usage, scan::Changes};
use std::time::Duration;

/// Deterministic sample data for trying all views without running a build.
pub fn sample() -> Receipt {
    let groups: Vec<_> = [
        ("target/debug/deps", 46080),
        ("target/debug/incremental", 17664),
        ("target/debug/build", 12160),
        ("target/debug/old-binary", -9216),
        ("dist/aftermath", 704),
        ("dist/preview.png", 384),
        ("reports/previous.json", -128),
        ("reports/build.json", 96),
        ("target/debug/.fingerprint", 64),
        ("dist/README.md", 8),
        ("reports/timing.csv", 4),
    ]
    .into_iter()
    .map(|(p, kib)| (p.into(), kib * 1024))
    .collect();
    Receipt {
        name: "cargo · demo".into(),
        usage: Usage {
            code: 0,
            elapsed: Duration::from_millis(1872),
            peak: Some(321_912_832),
            user: Duration::from_millis(3280),
            system: Duration::from_millis(430),
        },
        disk: Some(Changes {
            net: groups.iter().map(|(_, n)| n).sum(),
            groups,
            created: 284,
            removed: 12,
        }),
        errors: 0,
        scan_detail: None,
        scan_time: Duration::ZERO,
        demo: true,
    }
}
