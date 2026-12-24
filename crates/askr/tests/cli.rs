//! CLI integration tests for `askr`.

use std::process::Command;

#[test]
fn exits_0_with_default_output() {
    let out = Command::new(env!("CARGO_BIN_EXE_askr"))
        .env_clear()
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"askr\n");
}
