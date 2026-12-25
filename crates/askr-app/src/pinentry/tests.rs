use std::cell::RefCell;
use std::collections::VecDeque;

use askr_core::SecretString;

use super::*;

type Answer = Result<PromptOutcome, PinentryFailure>;

/// Answers prompts from a script and records what was asked.
#[derive(Default)]
struct FakeUi {
    answers: RefCell<VecDeque<Answer>>,
    asked: RefCell<Vec<(PromptSpec, Option<Duration>)>>,
}

impl FakeUi {
    fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
        Self {
            answers: RefCell::new(answers.into_iter().collect()),
            asked: RefCell::default(),
        }
    }

    fn spec(&self, index: usize) -> PromptSpec {
        self.asked.borrow()[index].0.clone()
    }
}

impl PinentryUi for FakeUi {
    fn prompt(&self, spec: PromptSpec, timeout: Option<Duration>) -> Answer {
        self.asked.borrow_mut().push((spec, timeout));
        self.answers
            .borrow_mut()
            .pop_front()
            .expect("a prompt the script has no answer for")
    }
}

fn typed(secret: &str) -> Answer {
    Ok(PromptOutcome::Submitted {
        secret: Some(SecretString::new(secret)),
        choice: false,
    })
}

fn confirmed() -> Answer {
    Ok(PromptOutcome::Submitted {
        secret: None,
        choice: false,
    })
}

/// Serve `requests` and return the reply lines after the greeting.
fn replies(requests: impl AsRef<[u8]>, ui: &FakeUi) -> Vec<String> {
    let mut output = Vec::new();
    serve(requests.as_ref(), &mut output, ui).unwrap();
    let output = String::from_utf8(output).unwrap();
    let mut lines = output.lines().map(str::to_owned);
    assert_eq!(lines.next().as_deref(), Some("OK Pleased to meet you"));
    lines.collect()
}

#[test]
fn unlocks_a_key_the_way_gpg_agent_asks() {
    let ui = FakeUi::new([typed("p%ss wörd")]);
    let got = replies(
        "OPTION grab\n\
         OPTION ttyname=/dev/pts/1\n\
         OPTION ttytype=xterm-256color\n\
         OPTION lc-ctype=en_US.UTF-8\n\
         OPTION default-ok=_OK\n\
         OPTION default-cancel=_Abort\n\
         OPTION default-prompt=PIN:\n\
         OPTION touch-file=/run/user/1000/gnupg/S.gpg-agent\n\
         OPTION owner=123/1000 host\n\
         SETKEYINFO n/0123456789ABCDEF\n\
         SETDESC Please enter the passphrase%0A%22Alice <alice@example.org>%22\n\
         SETPROMPT Passphrase:\n\
         GETPIN\n\
         BYE\n",
        &ui,
    );

    let mut expected = vec!["OK"; 12];
    expected.extend(["D p%25ss wörd", "OK", "OK closing connection"]);
    assert_eq!(got, expected);

    let spec = ui.spec(0);
    assert_eq!(
        spec.description.as_deref(),
        Some("Please enter the passphrase\n\"Alice <alice@example.org>\"")
    );
    assert_eq!(spec.placeholder, "Passphrase");
    assert_eq!(spec.continue_label, "OK");
    assert_eq!(spec.cancel_label, "Abort");
    assert_eq!(
        spec.mode,
        PromptMode::Password {
            masked: true,
            confirm: false,
            show_strength: false,
        }
    );
}

#[test]
fn new_passphrase_is_repeated_and_settings_of_one_prompt_are_dropped() {
    let ui = FakeUi::new([typed("new"), typed("again")]);
    let got = replies(
        "SETREPEATERROR does not match\nSETREPEATOK match\nSETREPEAT Repeat:\n\
         SETQUALITYBAR Quality:\nSETQUALITYBAR_TT tip\nSETERROR too short\n\
         GETPIN\nGETPIN\n",
        &ui,
    );
    assert_eq!(got[6..], ["S PIN_REPEATED", "D new", "OK", "D again", "OK"]);

    let first = ui.spec(0);
    assert_eq!(
        first.mode,
        PromptMode::Password {
            masked: true,
            confirm: true,
            show_strength: true,
        }
    );
    assert_eq!(first.repeat_placeholder, "Repeat");
    assert_eq!(first.mismatch_message, "does not match");
    assert_eq!(first.warning.as_deref(), Some("too short"));

    let second = ui.spec(1);
    assert_eq!(
        second.mode,
        PromptMode::Password {
            masked: true,
            confirm: false,
            show_strength: false,
        }
    );
    assert_eq!(second.warning, None);
}

#[test]
fn empty_passphrase_sends_no_data() {
    let ui = FakeUi::new([typed("")]);
    assert_eq!(replies("SETREPEAT\nGETPIN\n", &ui), ["OK", "OK"]);
}

#[test]
fn passphrase_failures_map_to_gpg_errors() {
    let ui = FakeUi::new([
        Ok(PromptOutcome::Cancelled),
        Err(PinentryFailure::TimedOut),
        Err(PinentryFailure::Unavailable("no Wayland\ndisplay".into())),
    ]);
    assert_eq!(
        replies("GETPIN\nGETPIN\nGETPIN\n", &ui),
        [
            "ERR 83886179 Operation cancelled <Pinentry>",
            "ERR 83886142 Timeout <Pinentry>",
            "ERR 83886165 No pinentry <no Wayland display>",
        ]
    );
}

#[test]
fn confirm_tells_no_from_cancel() {
    let ui = FakeUi::new([
        confirmed(),
        Ok(PromptOutcome::Rejected),
        Ok(PromptOutcome::Cancelled),
    ]);
    let got = replies(
        "SETOK Yes\nSETNOTOK No\nCONFIRM\nCONFIRM\nCONFIRM --focus=cancel\n",
        &ui,
    );
    assert_eq!(
        got[2..],
        [
            "OK",
            "ERR 83886194 Not confirmed <Pinentry>",
            "ERR 83886179 Operation cancelled <Pinentry>",
        ]
    );
    let spec = ui.spec(0);
    assert_eq!(spec.mode, PromptMode::Confirm);
    assert_eq!(spec.continue_label, "Yes");
    assert_eq!(spec.reject_label.as_deref(), Some("No"));
    assert!(!spec.focus_cancel);
    assert!(ui.spec(2).focus_cancel);
}

#[test]
fn messages_have_one_button_and_are_acknowledged_when_dismissed() {
    let ui = FakeUi::new([
        confirmed(),
        Ok(PromptOutcome::Cancelled),
        Err(PinentryFailure::Unavailable("gone".into())),
    ]);
    assert_eq!(
        replies("MESSAGE\nCONFIRM --one-button\nMESSAGE\n", &ui),
        ["OK", "OK", "ERR 83886165 No pinentry <gone>"]
    );
    assert_eq!(ui.spec(0).mode, PromptMode::Message);
    assert_eq!(ui.spec(1).mode, PromptMode::Message);
}

#[test]
fn reset_drops_texts_but_keeps_options_and_timeout() {
    let ui = FakeUi::new([typed("a"), typed("b")]);
    replies(
        "OPTION default-ok=_Go\nSETTIMEOUT 30\nSETTITLE Title\nSETDESC text\nGETPIN\n\
         RESET\nGETPIN\n",
        &ui,
    );
    assert_eq!(ui.spec(0).heading, "Title");
    let reset = ui.spec(1);
    assert_eq!(reset.heading, "Authentication required");
    assert_eq!(reset.description, None);
    assert_eq!(reset.continue_label, "Go");
    assert_eq!(ui.asked.borrow()[1].1, Some(Duration::from_secs(30)));
}

#[test]
fn timeout_is_bounded_and_zero_means_the_frontends_own() {
    let ui = FakeUi::new([typed("a"), typed("b")]);
    let got = replies(
        "SETTIMEOUT 999999\nGETPIN\nSETTIMEOUT 0\nGETPIN\nSETTIMEOUT soon\n",
        &ui,
    );
    assert_eq!(
        got.last().unwrap(),
        "ERR 83886360 IPC parameter error <Pinentry>"
    );
    let asked = ui.asked.borrow();
    assert_eq!(asked[0].1, Some(Duration::from_secs(3600)));
    assert_eq!(asked[1].1, None);
}

#[test]
fn getinfo_reports_this_process() {
    let got = replies(
        "GETINFO pid\nGETINFO flavor\nGETINFO version\nGETINFO ttyinfo\nGETINFO shoe-size\n",
        &FakeUi::default(),
    );
    assert_eq!(
        got,
        [
            format!("D {}", std::process::id()).as_str(),
            "OK",
            "D askr",
            "OK",
            concat!("D ", env!("CARGO_PKG_VERSION")),
            "OK",
            "D - - - - - -",
            "OK",
            "ERR 83886360 IPC parameter error <Pinentry>",
        ]
    );
}

#[test]
fn unsupported_requests_get_the_errors_gpg_agent_tolerates() {
    // `gpg-agent` ignores exactly these two errors for features a pinentry may lack.
    let got = replies(
        "SETGENPIN Suggest\nOPTION constraints-enforce\nOPTION formatted-passphrase\n\
         OPTION allow-external-password-cache\nWHAT\n",
        &FakeUi::default(),
    );
    assert_eq!(
        got,
        [
            "ERR 83886355 Unknown IPC command <Pinentry>",
            "ERR 83886254 Unknown option <Pinentry>",
            "ERR 83886254 Unknown option <Pinentry>",
            "ERR 83886254 Unknown option <Pinentry>",
            "ERR 83886355 Unknown IPC command <Pinentry>",
        ]
    );
}

#[test]
fn blank_lines_comments_crlf_and_a_missing_last_newline_are_fine() {
    let got = replies("\n# comment\n\r\nnop\r\nNOP", &FakeUi::default());
    assert_eq!(got, ["OK", "OK"]);
}

#[test]
fn overlong_and_non_utf8_lines_do_not_break_the_session() {
    let mut requests = b"SETDESC ".to_vec();
    requests.extend(vec![b'x'; 50_000]);
    requests.extend(b"\nSETDESC \xff\xfe\nGETPIN\n");
    let ui = FakeUi::new([typed("ok")]);
    assert_eq!(
        replies(requests, &ui),
        [
            "ERR 83886343 Line passed to IPC too long <Pinentry>",
            "OK",
            "D ok",
            "OK",
        ]
    );
    assert_eq!(ui.spec(0).description.as_deref(), Some("\u{FFFD}\u{FFFD}"));
}

#[test]
fn a_line_of_exactly_the_maximum_length_is_accepted() {
    let line = |len: usize, ending: &str| format!("NOP {}{ending}", "x".repeat(len - 4));
    for ending in ["\n", "\r\n"] {
        assert_eq!(
            replies(line(MAX_LINE_BYTES, ending), &FakeUi::default()),
            ["OK"]
        );
    }
    let got = replies(line(MAX_LINE_BYTES + 3, "\n"), &FakeUi::default());
    assert_eq!(got, ["ERR 83886343 Line passed to IPC too long <Pinentry>"]);
}

#[test]
fn long_failure_reasons_stay_within_one_line() {
    let ui = FakeUi::new([Err(PinentryFailure::Unavailable("é".repeat(1500)))]);
    let got = replies("GETPIN\n", &ui);
    assert_eq!(got.len(), 1);
    assert!(got[0].len() <= MAX_LINE_BYTES);
}

#[test]
fn a_client_that_hangs_up_is_an_error_not_a_panic() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let err = serve(&b"NOP\n"[..], Closed, &FakeUi::default()).unwrap_err();
    assert!(err.to_string().starts_with("pinentry connection failed"));
}
