//! Metadata-only snapshots of regular files in the working tree.
//!
//! Allocated file bytes are a measure of the tree's footprint. They can differ
//! from free-space changes, e.g. for shared extents, open unlinked files, or
//! hard links outside the tree.

mod compare;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub use compare::{Changes, compare};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct FileId {
    device: u64,
    inode: u64,
}

struct File {
    path: PathBuf,
    id: FileId,
    bytes: i64,
}

#[derive(Default)]
pub struct Snapshot {
    // Walking siblings in name order yields files in path-component order.
    // This lets us merge the two lists directly, even for large source trees.
    files: Vec<File>,
    links: HashMap<FileId, Vec<usize>>,
    pub errors: usize,
    pub first_error: Option<String>,
}

impl Snapshot {
    fn record_error(&mut self, root: &Path, path: &Path, reason: impl std::fmt::Display) {
        self.errors += 1;
        self.first_error.get_or_insert_with(|| {
            let location = match path.strip_prefix(root) {
                Ok(p) if !p.as_os_str().is_empty() => crate::clean(p),
                _ => "scan root".to_owned(),
            };
            format!("{location} ({reason})")
        });
    }

    fn walk_error(&mut self, root: &Path, error: walkdir::Error) {
        let path = error.path().unwrap_or(root);
        match error.io_error() {
            Some(reason) => self.record_error(root, path, reason),
            None => self.record_error(root, path, "could not read entry"),
        }
    }
}

pub fn scan(root: &Path) -> Snapshot {
    scan_filtered(root, &[])
}

/// Prune exact paths relative to `root`, including all children of excluded
/// directories. A failed walk is recorded so callers can suppress partial data.
pub fn scan_filtered(root: &Path, excludes: &[PathBuf]) -> Snapshot {
    let mut snapshot = Snapshot::default();
    let excludes: Vec<_> = excludes.iter().map(|path| root.join(path)).collect();
    let entries = WalkDir::new(root)
        .follow_root_links(false)
        .follow_links(false)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            excludes.is_empty()
                || entry.depth() == 0
                || !excludes.iter().any(|path| entry.path() == path)
        });
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                snapshot.walk_error(root, error);
                continue;
            }
        };
        // The command may have replaced the working directory during execution.
        if entry.depth() == 0 && !entry.file_type().is_dir() {
            snapshot.record_error(root, root, "no longer a directory");
            continue;
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(meta) => meta,
            Err(error) => {
                snapshot.walk_error(root, error);
                continue;
            }
        };
        if !meta.is_file() {
            snapshot.record_error(root, entry.path(), "file type changed during scan");
            continue;
        }
        let id = FileId {
            device: meta.dev(),
            inode: meta.ino(),
        };
        if meta.nlink() > 1 {
            snapshot
                .links
                .entry(id)
                .or_default()
                .push(snapshot.files.len());
        }
        // Linux reports st_blocks in 512-byte units, regardless of filesystem
        // block size. Logical length would overcharge sparse files.
        snapshot.files.push(File {
            path: entry.path().strip_prefix(root).unwrap().to_owned(),
            id,
            bytes: meta.blocks() as i64 * 512,
        });
    }
    snapshot
}
