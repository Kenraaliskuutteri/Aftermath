use super::*;
use input::Key;
use unicode_width::UnicodeWidthStr;

fn receipt(changes: Option<&Changes>) -> Receipt<'_> {
    Receipt {
        name: "cargo",
        code: 1,
        elapsed: Duration::from_secs(3),
        peak: Some(1024),
        changes,
        errors: usize::from(changes.is_none()),
        scan_detail: changes
            .is_none()
            .then_some("After command · cache (Permission denied)"),
    }
}

fn verify_bounds(s: &Screen) {
    for part in s.out.split("\x1b[").skip(1) {
        if part == "2J" {
            continue;
        }
        let (at, text) = part.split_once('H').unwrap();
        let (row, col) = at.split_once(';').unwrap();
        assert!(row.parse::<usize>().unwrap() <= s.h);
        assert!(
            col.parse::<usize>().unwrap() - 1 + text.width() <= s.w,
            "{text} wider than {} cols",
            s.w
        );
    }
}

#[test]
fn full_and_compact_receipts_resize_on_layout_boundaries() {
    let mut changes = Changes::default();
    changes.groups.push(("构建/目录/".repeat(34).into(), -1024));
    let r = receipt(Some(&changes));
    let mut view = View::new(&changes.groups);
    for w in [0, 5, 27, 28, 36, 47, 48, 57, 58, 71, 72, 80, 140, 256] {
        for h in [0, 10, 11, 15, 16, 20, 21, 24, 80] {
            let mut s = Screen {
                w,
                h,
                ..Default::default()
            };
            for tick in [0, 5, 10, 30] {
                view.tick = tick;
                s.out.clear();
                s.paint(&r, &view);
                verify_bounds(&s);
                if fits(w, h) {
                    assert!(s.out.contains("CARGO") || s.out.contains("C A R G O"));
                    assert!(s.out.contains("-1.0 KiB"));
                    assert!(s.out.contains("EXIT 1"));
                }
            }
        }
    }
}

#[test]
fn help_and_empty_filter_preserve_selection_safety() {
    let mut changes = Changes::default();
    changes.groups.push(("build".into(), -1024));
    let mut view = View::new(&changes.groups);
    let mut s = Screen {
        w: 28,
        h: 11,
        ..Default::default()
    };
    for key in [Key::Filter, Key::Last, Key::PageDown] {
        view.apply(key, &changes.groups, 1);
    }
    s.paint(&receipt(Some(&changes)), &view);
    assert!(s.out.contains("No matches"));
    view.apply(Key::Help, &changes.groups, 1);
    s.out.clear();
    s.paint(&receipt(Some(&changes)), &view);
    verify_bounds(&s);
    assert!(s.out.contains("Return to shell"));
    assert!(!s.out.contains("No matches"));
}

#[test]
fn scan_errors_never_show_a_fabricated_zero() {
    let mut s = Screen {
        w: 80,
        h: 24,
        ..Default::default()
    };
    s.paint(&receipt(None), &View::default());
    assert!(s.out.contains("Disk scan incomplete"));
    assert!(s.out.contains("n/a"));
    assert!(!s.out.contains("No disk size changes"));
}

#[test]
fn wide_characters_are_never_cut_in_half() {
    let mut s = Screen {
        w: 12,
        h: 1,
        ..Default::default()
    };
    s.put(8, 0, screen::ICE, 4, "a文件");
    assert!(s.out.ends_with("a文"));
    assert_eq!(screen::shorten("dir/目录", 4), "…录");
}

#[test]
fn byte_toggle_keeps_selection_and_exact_values() {
    let changes = Changes {
        net: 1_000_000_000_000,
        groups: vec![("out".into(), 1_000_000_001_024), ("old".into(), -1024)],
        ..Default::default()
    };
    let mut view = View::new(&changes.groups);
    view.apply(Key::Down, &changes.groups, 4);
    view.apply(Key::Bytes, &changes.groups, 4);
    for (w, h) in [(28, 13), (58, 21), (100, 28)] {
        let mut s = Screen {
            w,
            h,
            ..Default::default()
        };
        s.paint(&receipt(Some(&changes)), &view);
        verify_bounds(&s);
        for value in ["+1000000000000 B", "+1000000001024 B", "-1024 B", "RSS"] {
            assert!(s.out.contains(value), "{value} at {w}x{h}");
        }
    }
    view.apply(Key::Bytes, &changes.groups, 4);
    assert!(!view.bytes);
    assert_eq!(view.index, 1);
}

#[test]
fn empty_states_explain_why_the_table_is_missing() {
    let unchanged = Changes::default();
    let renamed = Changes {
        created: 1,
        removed: 1,
        ..Changes::default()
    };
    for (changes, title, detail) in [
        (
            Some(&unchanged),
            "No disk size changes",
            "No paths added or removed",
        ),
        (Some(&renamed), "Paths changed", "same allocated size"),
        (None, "Disk scan incomplete", "Permission denied"),
    ] {
        for (w, h) in [(28, 11), (58, 16), (90, 26)] {
            let mut screen = Screen {
                w,
                h,
                ..Default::default()
            };
            screen.paint(&receipt(changes), &View::default());
            verify_bounds(&screen);
            assert!(screen.out.contains(title));
            assert!(!screen.out.contains("0 / 0"));
            assert!(!screen.out.contains("s sort"));
            if w == 90 {
                assert!(screen.out.contains(detail));
            }
        }
    }
}

#[test]
fn empty_shrink_filter_can_return_to_all_paths() {
    let changes = Changes {
        groups: vec![("build".into(), 4096)],
        ..Default::default()
    };
    let mut view = View::new(&changes.groups);
    let mut screen = Screen {
        w: 80,
        h: 24,
        ..Default::default()
    };
    for _ in 0..2 {
        view.apply(Key::Filter, &changes.groups, 1);
    }
    screen.paint(&receipt(Some(&changes)), &view);
    assert!(screen.out.contains("Press f to show all paths"));
    view.apply(Key::Filter, &changes.groups, 1);
    screen.out.clear();
    screen.paint(&receipt(Some(&changes)), &view);
    assert!(screen.out.contains("build"));
}
