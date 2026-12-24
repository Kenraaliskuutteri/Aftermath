use super::*;
use std::fs;
use std::os::unix::fs::symlink;
use tempfile::tempdir;

fn allocated(path: &Path) -> i64 {
    fs::metadata(path).unwrap().blocks() as i64 * 512
}

#[test]
fn adding_and_removing_an_earlier_alias_does_not_move_allocations() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let original = root.join("z");
    let alias = root.join("a");
    fs::write(&original, b"existing").unwrap();

    let before = scan(root);
    fs::hard_link(&original, &alias).unwrap();
    let added = compare(before, scan(root), 1);
    assert_eq!((added.created, added.removed), (1, 0));
    assert!(added.groups.is_empty());

    let before = scan(root);
    fs::remove_file(alias).unwrap();
    let removed = compare(before, scan(root), 1);
    assert_eq!((removed.created, removed.removed), (0, 1));
    assert!(removed.groups.is_empty());
}

#[test]
fn resizing_a_linked_file_is_attributed_once_to_the_surviving_path() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let keep = root.join("keep");
    fs::write(&keep, []).unwrap();
    fs::hard_link(&keep, root.join("a")).unwrap();
    let before = scan(root);
    fs::rename(root.join("a"), root.join("b")).unwrap();
    fs::write(root.join("b"), [0x33; 65536]).unwrap();
    let size = allocated(&keep);
    let diff = compare(before, scan(root), 1);
    assert_eq!((diff.created, diff.removed), (1, 1));
    assert_eq!(diff.net, size);
    if size != 0 {
        assert_eq!(diff.groups, [(PathBuf::from("keep"), size)]);
    }
}

#[test]
fn rename_counts_paths_and_reports_a_move_across_groups() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("a")).unwrap();
    fs::create_dir(root.join("b")).unwrap();
    fs::write(root.join("a/file"), b"move").unwrap();
    let before = scan(root);
    fs::rename(root.join("a/file"), root.join("b/file")).unwrap();
    let diff = compare(before, scan(root), 1);
    assert_eq!((diff.created, diff.removed, diff.net), (1, 1, 0));
    let size = allocated(&root.join("b/file"));
    if size != 0 {
        assert_eq!(
            diff.groups,
            [(PathBuf::from("a"), -size), (PathBuf::from("b"), size)]
        );
    }
}

#[test]
fn sparse_files_use_allocated_size_and_symlinks_are_ignored() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let path = root.join(".sparse");
    fs::File::create(&path).unwrap().set_len(1 << 30).unwrap();
    symlink(&path, root.join("duplicate")).unwrap();
    symlink(root, root.join("cycle")).unwrap();
    symlink(root.join("missing"), root.join("dangling")).unwrap();
    let after = scan(root);
    assert_eq!(after.errors, 0);
    let diff = compare(Snapshot::default(), after, 1);
    assert_eq!(diff.created, 1);
    assert_eq!(diff.net, allocated(&path));
}

#[test]
fn excludes_are_relative_and_match_only_the_requested_paths() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    for file in [
        "cache/skip",
        "cache.old/keep",
        "src/cache/keep",
        "src/deep/skip",
        "single",
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"content").unwrap();
    }
    let snapshot = scan_filtered(root, &["cache".into(), "src/deep".into(), "single".into()]);
    assert_eq!(snapshot.errors, 0);
    let paths: Vec<_> = snapshot.files.iter().map(|f| f.path.as_path()).collect();
    assert_eq!(
        paths,
        [Path::new("cache.old/keep"), Path::new("src/cache/keep")]
    );
}

#[test]
fn disappeared_or_replaced_root_is_an_error() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("replaced");
    assert!(scan(&root).errors > 0);
    fs::write(&root, b"file").unwrap();
    assert!(scan(&root).errors > 0);
    fs::remove_file(&root).unwrap();
    symlink(dir.path(), &root).unwrap();
    assert!(scan(&root).errors > 0);
}

#[test]
fn component_order_handles_prefixes_and_non_utf8_names() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("a")).unwrap();
    fs::write(root.join("a/z"), b"x").unwrap();
    fs::write(root.join("a.txt"), b"x").unwrap();
    fs::write(root.join(OsStr::from_bytes(b"file-\xff")), b"x").unwrap();
    let before = scan(root);
    assert!(before.files.is_sorted_by_key(|file| &file.path));
    fs::write(root.join("a/x"), b"x").unwrap();
    fs::remove_file(root.join("a.txt")).unwrap();
    let diff = compare(before, scan(root), 2);
    assert_eq!((diff.created, diff.removed), (1, 1));
}
