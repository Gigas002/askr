//! `skel` end to end: the real binary, with a cleared environment and a temporary HOME.

use std::path::Path;
use std::process::{Command, Output};

fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_skel"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .current_dir(home)
        .output()
        .expect("skel runs")
}

#[test]
fn greets_on_stdout_and_exits_0() {
    let home = tempfile::tempdir().unwrap();
    let o = run(home.path(), &["Ada"]);
    assert_eq!(o.status.code(), Some(0));
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(out.starts_with("Hello, Ada!\n"), "{out}");
    assert!(o.stderr.is_empty());
}
