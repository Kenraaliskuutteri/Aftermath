use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    #[default]
    Auto,
    Plain,
    Json,
}

pub enum Action {
    Help,
    Version,
    Demo(Mode),
    Run(Options),
}

pub struct Options {
    pub mode: Mode,
    pub root: PathBuf,
    pub exclude: Vec<PathBuf>,
    pub depth: usize,
    pub program: OsString,
    pub args: Vec<OsString>,
}

fn relative(value: OsString) -> Result<PathBuf, String> {
    let mut name = PathBuf::new();
    for component in Path::new(&value).components() {
        match component {
            Component::Normal(part) => name.push(part),
            Component::CurDir => (),
            _ => return Err("--exclude requires a relative path without '..'".into()),
        }
    }
    if name.as_os_str().is_empty() {
        return Err("--exclude needs a file or subdirectory".into());
    }
    Ok(name)
}

pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Action, String> {
    let mut depth = None;
    let mut root = None;
    let mut exclude = Vec::new();
    let mut mode = Mode::Auto;
    let mut demo = false;
    let program = loop {
        let Some(arg) = args.next() else {
            if demo && root.is_none() && exclude.is_empty() && depth.is_none() {
                return Ok(Action::Demo(mode));
            }
            if demo {
                return Err("--demo only takes output options".into());
            }
            return Err("missing command".into());
        };
        match arg.to_str() {
            Some("--help" | "-h") => return Ok(Action::Help),
            Some("--version" | "-V") => return Ok(Action::Version),
            Some("--demo") => demo = true,
            Some("--json" | "--plain") => {
                let selected = if arg == "--json" {
                    Mode::Json
                } else {
                    Mode::Plain
                };
                if mode != Mode::Auto && mode != selected {
                    return Err("choose either --plain or --json".into());
                }
                mode = selected;
            }
            Some("--depth" | "-d") => {
                let value = args
                    .next()
                    .and_then(|v| v.to_str()?.parse::<usize>().ok())
                    .filter(|n| *n > 0);
                depth = Some(value.ok_or("--depth needs a positive integer")?);
            }
            Some("--root") => {
                let path = args
                    .next()
                    .filter(|v| !v.is_empty())
                    .ok_or("--root needs a directory")?;
                if root.replace(PathBuf::from(path)).is_some() {
                    return Err("only one --root is supported".into());
                }
            }
            Some("--exclude") => {
                exclude.push(relative(args.next().ok_or("--exclude needs a path")?)?)
            }
            Some("--") => break args.next().ok_or("missing command after --")?,
            Some(s) if s.starts_with('-') => {
                return Err(format!("unknown option {}", s.escape_default()));
            }
            _ => break arg,
        }
    };
    if demo {
        return Err("--demo cannot be combined with a command".into());
    }
    Ok(Action::Run(Options {
        mode,
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        exclude,
        depth: depth.unwrap_or(1),
        program,
        args: args.collect(),
    }))
}
