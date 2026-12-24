#[cfg(not(target_os = "linux"))]
compile_error!("Aftermath v0.1 supports Linux only.");

mod cli;
mod demo;
mod format;
mod output;
mod runner;
mod scan;
mod tui;

use cli::{Action, Options};
use format::{clean, size};
use std::{
    env, fs, io,
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};

struct Receipt {
    name: String,
    usage: runner::Usage,
    disk: Option<scan::Changes>,
    errors: usize,
    scan_detail: Option<String>,
    scan_time: Duration,
    demo: bool,
}

fn measure(options: Options) -> Result<Receipt, (u8, String)> {
    let root = fs::canonicalize(&options.root).map_err(|e| {
        (
            2,
            format!(
                "cannot open measurement root {} ({e})",
                clean(&options.root)
            ),
        )
    })?;
    if !root.is_dir() {
        return Err((
            2,
            format!("expected a directory for --root ({})", clean(&root)),
        ));
    }
    let program = Path::new(&options.program);
    let name = clean(program.file_name().map(Path::new).unwrap_or(program));
    let snapshot = || {
        if options.exclude.is_empty() {
            scan::scan(&root)
        } else {
            scan::scan_filtered(&root, &options.exclude)
        }
    };
    let start = Instant::now();
    let before = snapshot();
    let before_time = start.elapsed();
    let usage = runner::execute(&options).map_err(|e| {
        let code = if e.kind() == io::ErrorKind::NotFound {
            127
        } else {
            126
        };
        let hint = match e.kind() {
            io::ErrorKind::NotFound => "Check the path or PATH.",
            io::ErrorKind::PermissionDenied => "Check execute permissions.",
            _ => "Check the executable.",
        };
        (
            code,
            format!("could not run {} ({e}). {hint}", clean(program)),
        )
    })?;
    let finish = Instant::now();
    let after = snapshot();
    let errors = before.errors + after.errors;
    let scan_detail = match (&before.first_error, &after.first_error) {
        (Some(message), _) => Some(format!("Before command · {message}")),
        (_, Some(message)) => Some(format!("After command · {message}")),
        _ => None,
    };
    let disk = (errors == 0).then(|| scan::compare(before, after, options.depth));
    Ok(Receipt {
        name,
        usage,
        disk,
        errors,
        scan_detail,
        scan_time: before_time + finish.elapsed(),
        demo: false,
    })
}

fn run() -> Result<u8, (u8, String)> {
    let action = cli::parse(env::args_os().skip(1))
        .map_err(|message| (2, format!("{message}\nTry 'aftermath --help'.")))?;
    let (receipt, mode) = match action {
        Action::Help => {
            println!(
                "aftermath {}\n{}",
                env!("CARGO_PKG_VERSION"),
                include_str!("help.txt")
            );
            return Ok(0);
        }
        Action::Version => {
            println!("aftermath {}", env!("CARGO_PKG_VERSION"));
            return Ok(0);
        }
        Action::Demo(mode) => (demo::sample(), mode),
        Action::Run(options) => {
            let mode = options.mode;
            (measure(options)?, mode)
        }
    };
    // A broken reporting stream should never override the child's exit code.
    let _ = output::display(&receipt, mode);
    Ok(receipt.usage.code as u8)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err((code, message)) => {
            eprintln!("aftermath: {message}");
            ExitCode::from(code)
        }
    }
}
