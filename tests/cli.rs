use std::{
    fs,
    os::unix::fs::MetadataExt,
    process::{Command, Output},
};
use tempfile::tempdir;
const BIN: &str = env!("CARGO_BIN_EXE_aftermath");
fn receipt(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stderr).unwrap()
}

#[test]
fn command_status_and_stdout_pass_through() {
    let dir = tempdir().unwrap();
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .args(["--json", "sh", "-c", "printf hello; touch new; exit 42"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(42));
    assert_eq!(out.stdout, b"hello");
    assert_eq!(receipt(&out)["disk"]["created"], 1);
    assert_eq!(receipt(&out)["exit_code"], 42);
}

#[test]
fn counts_allocated_blocks_once_and_skips_symlinks() {
    let dir = tempdir().unwrap();
    let script = "mkdir -p a/b; echo text > a/b/file; ln a/b/file link; \
                  ln -s a/b/file symlink; truncate -s 1G sparse";
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .args(["--json", "--depth", "2", "sh", "-ec", script])
        .output()
        .unwrap();
    assert!(out.status.success());
    let disk = &receipt(&out)["disk"];
    assert_eq!(disk["created"], 3);
    let bytes = fs::metadata(dir.path().join("a/b/file")).unwrap().blocks() * 512;
    assert_eq!(disk["net_bytes"], bytes);
    if bytes > 0 {
        assert_eq!(disk["changes"][0]["path"], "a/b");
    }
}

#[test]
fn deletion_and_unmodified_runs() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("old");
    fs::write(&file, b"test").unwrap();
    let bytes = fs::metadata(file).unwrap().blocks() as i64 * 512;
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .args(["--json", "rm", "old"])
        .output()
        .unwrap();
    assert_eq!(receipt(&out)["disk"]["net_bytes"], -bytes);
    assert_eq!(receipt(&out)["disk"]["removed"], 1);
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .args(["--json", "true"])
        .output()
        .unwrap();
    assert_eq!(receipt(&out)["disk"]["net_bytes"], 0);
}

#[test]
fn rejects_bad_depth_before_executing() {
    let dir = tempdir().unwrap();
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .args(["--depth", "0", "touch", "unexpected"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!dir.path().join("unexpected").exists());
}

#[test]
fn missing_program_has_shell_exit_code() {
    let dir = tempdir().unwrap();
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .arg("./missing")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(127));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Check the path or PATH"));
}

#[test]
fn signals_are_reported_as_shell_codes() {
    let dir = tempdir().unwrap();
    let out = Command::new(BIN)
        .current_dir(dir.path())
        .args(["--json", "sh", "-c", "kill -TERM $$"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(143));
    assert_eq!(receipt(&out)["exit_code"], 143);
}
