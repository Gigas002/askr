//! `skel-tui` end to end: the real binary, with a cleared environment and a temporary
//! HOME. Its input and output are pipes here, never a terminal, so what is tested is
//! everything before the screen.

use std::process::{Command, Stdio};

#[test]
fn without_a_terminal_it_says_so_and_exits_2() {
    let home = tempfile::tempdir().unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_skel-tui"))
        .env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .stdin(Stdio::null())
        .output()
        .expect("skel-tui runs");
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(o.stderr).unwrap(),
        "error: skel-tui needs a terminal\n"
    );
    assert!(o.stdout.is_empty());
}
