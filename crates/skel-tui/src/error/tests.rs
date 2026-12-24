use super::*;

#[test]
fn no_terminal_is_bad_usage() {
    assert_eq!(Error::NoTerminal.exit_code(), 2);
    assert_eq!(Error::NoTerminal.to_string(), "skel-tui needs a terminal");
}

#[test]
fn a_terminal_failure_says_what_failed() {
    let e = Error::from(io::Error::other("gone"));
    assert_eq!(e.exit_code(), 1);
    assert_eq!(e.to_string(), "the terminal failed: gone");
}
