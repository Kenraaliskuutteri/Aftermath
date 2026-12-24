use serde_json::Value;
use std::{
    fs,
    process::{Command, Output},
};
use tempfile::tempdir;
const BIN: &str = env!("CARGO_BIN_EXE_aftermath");

fn last_receipt(out: &Output) -> Value {
    let line = out
        .stderr
        .split(|c| *c == b'\n')
        .rfind(|line| !line.is_empty())
        .unwrap();
    serde_json::from_slice(line).unwrap()
}

#[test]
fn scope_only_changes_what_gets_measured() {
    let tmp = tempdir().unwrap();
    fs::create_dir(tmp.path().join("artifacts")).unwrap();
    let out=Command::new(BIN).current_dir(tmp.path()).args([
        "--json","--root","artifacts","--exclude","./cache","--exclude","ignored","-d","2","--",
        "sh","-ec", "mkdir -p artifacts/cache artifacts/bin; touch outside artifacts/cache/temp artifacts/ignored; echo ok > artifacts/bin/app; printf 'child stderr' >&2"
    ]).output().unwrap();
    assert!(out.status.success());
    assert!(tmp.path().join("outside").is_file());
    assert!(out.stderr.starts_with(b"child stderr\n"));
    let record = last_receipt(&out);
    assert_eq!(record["disk"]["created"], 1);
    assert_eq!(record["scan_errors"], 0);
    if record["disk"]["net_bytes"] != 0 {
        assert_eq!(record["disk"]["changes"][0]["path"], "bin/app");
    }
}

#[test]
fn bad_options_never_launch_the_command() {
    let tmp = tempdir().unwrap();
    for args in [
        &["--demo"][..],
        &["--unknown"],
        &["--root", "absent"],
        &["--exclude", ".."],
        &["--exclude", "/tmp"],
        &["--exclude", "."],
        &["--plain", "--json"],
        &["-d", "none"],
    ] {
        let out = Command::new(BIN)
            .current_dir(tmp.path())
            .args(args)
            .args(["touch", "unexpected"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(!tmp.path().join("unexpected").exists());
    }
}

#[test]
fn options_after_program_go_to_the_program() {
    let tmp = tempdir().unwrap();
    let out = Command::new(BIN)
        .current_dir(tmp.path())
        .args(["--plain", "printf", "%s", "--json"])
        .output()
        .unwrap();
    assert_eq!(out.stdout, b"--json");
    assert!(!out.stderr.contains(&0x1b));
    assert!(String::from_utf8_lossy(&out.stderr).contains("AFTERMATH"));
}

#[test]
fn demo_is_identified_balanced_and_repeatable() {
    let run = || {
        Command::new(BIN)
            .args(["--demo", "--json"])
            .output()
            .unwrap()
    };
    let out = run();
    assert!(out.status.success());
    assert_eq!(out.stderr, run().stderr);
    let r = last_receipt(&out);
    assert_eq!(r["demo"], true);
    assert_eq!(r["schema_version"], 1);
    let sum: i64 = r["disk"]["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["bytes"].as_i64().unwrap())
        .sum();
    assert_eq!(r["disk"]["net_bytes"], sum);
}

#[test]
fn incomplete_scan_preserves_exit_code_and_omits_disk() {
    let tmp = tempdir().unwrap();
    fs::create_dir(tmp.path().join("empty")).unwrap();
    let out = Command::new(BIN)
        .current_dir(tmp.path())
        .args(["--json", "--root", "empty", "rmdir", "empty"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let record = last_receipt(&out);
    assert!(record["disk"].is_null());
    assert!(record["scan_errors"].as_u64().unwrap() > 0);
}

#[test]
fn version_matches_manifest() {
    let out = Command::new(BIN).arg("--version").output().unwrap();
    assert_eq!(
        out.stdout,
        concat!("aftermath ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
}

#[test]
fn missing_root_after_command_is_reported_in_plain_mode() {
    let tmp = tempdir().unwrap();
    fs::create_dir(tmp.path().join("out")).unwrap();
    let out = Command::new(BIN)
        .current_dir(tmp.path())
        .args(["--plain", "--root", "out", "rmdir", "out"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stderr).unwrap();
    assert!(text.contains("unavailable (1 scan error)"));
    assert!(text.contains("After command · scan root"));
    assert!(text.contains("Check --root"));
    assert!(!text.contains(tmp.path().to_str().unwrap()));
}

#[test]
fn empty_file_is_a_path_change_even_with_no_allocated_blocks() {
    let tmp = tempdir().unwrap();
    let out = Command::new(BIN)
        .current_dir(tmp.path())
        .args(["--plain", "touch", "new"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stderr).unwrap();
    assert!(text.contains("1 created"));
    if std::os::unix::fs::MetadataExt::blocks(&fs::metadata(tmp.path().join("new")).unwrap()) == 0 {
        assert!(text.contains("Paths changed"));
    }
}
