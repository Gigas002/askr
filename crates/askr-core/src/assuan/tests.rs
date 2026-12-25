use super::*;

#[test]
fn errors_carry_the_pinentry_source() {
    // Values as printed by `gpg-error` and sent by the GnuPG pinentries.
    assert_eq!(GpgError::Canceled.value(), 83_886_179);
    assert_eq!(GpgError::NotConfirmed.value(), 83_886_194);
    assert_eq!(GpgError::Timeout.value(), 83_886_142);
    assert_eq!(GpgError::NoPinEntry.value(), 83_886_165);
    assert_eq!(GpgError::UnknownOption.value(), 83_886_254);
    assert_eq!(GpgError::LineTooLong.value(), 83_886_343);
    assert_eq!(GpgError::UnknownCommand.value(), 83_886_355);
    assert_eq!(GpgError::Parameter.value(), 83_886_360);
}

#[test]
fn commands_are_case_insensitive_and_keep_their_argument() {
    assert_eq!(
        split_command("setdesc Hello  World\r\n"),
        ("SETDESC".to_owned(), "Hello  World")
    );
    assert_eq!(split_command("GETPIN"), ("GETPIN".to_owned(), ""));
    assert_eq!(split_command(""), (String::new(), ""));
}

#[test]
fn options_accept_every_assuan_spelling() {
    for spelling in [
        "ttyname=/dev/tty1",
        "ttyname = /dev/tty1",
        "--ttyname /dev/tty1",
    ] {
        assert_eq!(split_option(spelling), ("ttyname", "/dev/tty1"));
    }
    assert_eq!(split_option("grab"), ("grab", ""));
    assert_eq!(split_option("default-ok=a=b"), ("default-ok", "a=b"));
    assert_eq!(split_option(""), ("", ""));
}

#[test]
fn percent_decoding_keeps_invalid_escapes_and_survives_bad_utf8() {
    assert_eq!(percent_decode("a%0Ab%25c"), "a\nb%c");
    assert_eq!(percent_decode("%C3%A9"), "é");
    assert_eq!(percent_decode("100% %zz %4"), "100% %zz %4");
    assert_eq!(percent_decode("%+1é%"), "%+1é%");
    assert_eq!(percent_decode("%FF"), "\u{FFFD}");
}

#[test]
fn data_escapes_only_what_would_break_a_line() {
    assert_eq!(&**data_lines(b""), b"");
    assert_eq!(
        &**data_lines("p%ä \r\n".as_bytes()),
        "D p%25ä %0D%0A\n".as_bytes()
    );
}

#[test]
fn long_data_is_split_without_breaking_an_escape_or_reallocating() {
    for data in [vec![b'%'; 5000], vec![b'a'; 5000], b"ab%".repeat(1500)] {
        let encoded = data_lines(&data);
        let mut decoded = String::new();
        for line in encoded.split_inclusive(|&b| b == b'\n') {
            assert!(line.len() <= MAX_LINE_BYTES + 1);
            let line = std::str::from_utf8(line).unwrap();
            let payload = line.strip_prefix("D ").unwrap().strip_suffix('\n').unwrap();
            decoded.push_str(&percent_decode(payload));
        }
        assert_eq!(decoded.as_bytes(), data);
        // The capacity is an upper bound computed up front: growing would leave copies.
        let escaped = data.len() * 3;
        assert!(encoded.len() <= escaped + (escaped / (MAX_LINE_BYTES - 4) + 1) * 3);
    }
}

#[test]
fn accelerator_marks_are_dropped() {
    assert_eq!(strip_accelerator("_OK"), "OK");
    assert_eq!(strip_accelerator("Save _as"), "Save as");
    assert_eq!(strip_accelerator("snake__case"), "snake_case");
    assert_eq!(strip_accelerator("tail_"), "tail");
}
