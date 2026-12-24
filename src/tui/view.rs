//! Keep indexes into the immutable receipt. No copies of path strings while browsing.
use super::input::Key;
use std::path::PathBuf;

pub(super) type Group = (PathBuf, i64);

#[derive(Default, Clone, Copy)]
pub(super) enum Filter {
    #[default]
    All,
    Growth,
    Shrink,
}

#[derive(Default)]
pub(super) struct View {
    pub rows: Vec<usize>,
    pub index: usize,
    pub paused: bool,
    pub bytes: bool,
    pub help: bool,
    pub tick: usize,
    pub max: u64,
    by_path: bool,
    pub filter: Filter,
}

impl View {
    pub fn new(groups: &[Group]) -> Self {
        let mut view = Self::default();
        view.rebuild(groups);
        view
    }

    fn rebuild(&mut self, groups: &[Group]) {
        let selected = self.rows.get(self.index).copied();
        self.rows.clear();
        self.rows
            .extend((0..groups.len()).filter(|&i| match self.filter {
                Filter::All => true,
                Filter::Growth => groups[i].1 > 0,
                Filter::Shrink => groups[i].1 < 0,
            }));
        // Receipt order is descending absolute change.
        self.max = self.rows.first().map_or(0, |&i| groups[i].1.unsigned_abs());
        if self.by_path {
            self.rows
                .sort_unstable_by(|&a, &b| groups[a].0.cmp(&groups[b].0));
        }
        self.index = selected
            .and_then(|id| self.rows.iter().position(|&i| i == id))
            .unwrap_or(0);
    }

    pub fn filter_label(&self) -> &'static str {
        match self.filter {
            Filter::All => "All",
            Filter::Growth => "Growth",
            Filter::Shrink => "Shrink",
        }
    }

    pub fn sort_label(&self) -> &'static str {
        if self.by_path { "Path" } else { "Size" }
    }

    pub fn apply(&mut self, key: Key, groups: &[Group], page: usize) -> bool {
        use Key::*;
        let last = self.rows.len().saturating_sub(1);
        match key {
            Exit => return true,
            Help => self.help = !self.help,
            Motion => self.paused = !self.paused,
            _ if self.help => {}
            Bytes => self.bytes = !self.bytes,
            Filter => {
                self.filter = match self.filter {
                    self::Filter::All => self::Filter::Growth,
                    self::Filter::Growth => self::Filter::Shrink,
                    self::Filter::Shrink => self::Filter::All,
                };
                self.rebuild(groups);
            }
            Sort => {
                self.by_path = !self.by_path;
                self.rebuild(groups);
            }
            Up => self.index = self.index.saturating_sub(1),
            Down => self.index = (self.index + 1).min(last),
            PageUp => self.index = self.index.saturating_sub(page),
            PageDown => self.index = (self.index + page).min(last),
            First => self.index = 0,
            Last => self.index = last,
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sorts_preserve_focus_and_filters_recalculate_scale() {
        let groups = vec![("z".into(), -7), ("a".into(), 4), ("c".into(), 2)];
        let mut view = View::new(&groups);
        view.apply(Key::Sort, &groups, 1);
        assert_eq!(view.rows, [1, 2, 0]);
        assert_eq!(view.index, 2);
        view.apply(Key::Filter, &groups, 1);
        assert_eq!((view.index, view.max), (0, 4));
        view.apply(Key::PageDown, &groups, 8);
        assert_eq!(view.index, 1);
        view.apply(Key::Filter, &groups, 1);
        assert_eq!(view.rows, [0]);
        assert_eq!((view.index, view.max), (0, 7));
    }
}
