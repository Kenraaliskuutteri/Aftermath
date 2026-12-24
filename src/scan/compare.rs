use super::Snapshot;
use std::cmp::{Ordering, Reverse};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Changes {
    pub created: usize,
    pub removed: usize,
    pub net: i64,
    pub groups: Vec<(PathBuf, i64)>,
}

impl Snapshot {
    /// Charge each linked file to a name that survives both snapshots whenever
    /// possible. Adding an earlier alias mustn't look like a move across groups.
    fn assign_links(&mut self, other: &Self) {
        for (id, names) in self.links.drain() {
            if names.len() < 2 {
                continue;
            }
            let owner = names
                .iter()
                .copied()
                .find(|&index| {
                    let path = &self.files[index].path;
                    other
                        .files
                        .binary_search_by(|file| file.path.cmp(path))
                        .is_ok_and(|i| other.files[i].id == id)
                })
                .unwrap_or(names[0]);
            for index in names {
                if index != owner {
                    self.files[index].bytes = 0;
                }
            }
        }
    }
}

pub fn compare(mut before: Snapshot, mut after: Snapshot, depth: usize) -> Changes {
    before.assign_links(&after);
    after.assign_links(&before);

    let mut changes = Changes::default();
    let mut groups = BTreeMap::new();
    let mut add = |path: &Path, delta: i64| {
        if delta != 0 {
            let group: PathBuf = path.components().take(depth).collect();
            *groups.entry(group).or_insert(0i64) += delta;
        }
    };

    let mut old = before.files.iter().peekable();
    let mut new = after.files.iter().peekable();
    while let (Some(a), Some(b)) = (old.peek(), new.peek()) {
        match a.path.cmp(&b.path) {
            Ordering::Less => {
                changes.removed += 1;
                add(&a.path, -a.bytes);
                old.next();
            }
            Ordering::Greater => {
                changes.created += 1;
                add(&b.path, b.bytes);
                new.next();
            }
            Ordering::Equal => {
                add(&b.path, b.bytes - a.bytes);
                old.next();
                new.next();
            }
        }
    }
    for file in old {
        changes.removed += 1;
        add(&file.path, -file.bytes);
    }
    for file in new {
        changes.created += 1;
        add(&file.path, file.bytes);
    }

    changes.groups = groups.into_iter().filter(|(_, n)| *n != 0).collect();
    // Stable sort preserves alphabetical order for ties.
    changes
        .groups
        .sort_by_key(|(_, n)| Reverse(n.unsigned_abs()));
    changes.net = changes.groups.iter().map(|(_, n)| n).sum();
    changes
}
