use super::*;

#[test]
fn sanitize_strips_ansi_and_control_chars_and_bounds_length() {
    let dirty = "\x1b[31mUnlock\x1b[0m\x07\tKeyring\nLine 2\r\n";
    assert_eq!(sanitize_text(dirty), "Unlock Keyring\nLine 2");
    assert_eq!(sanitize_single_line(dirty), "Unlock Keyring Line 2");

    let huge = "a".repeat(MAX_TEXT_CHARS + 500);
    assert_eq!(sanitize_text(&huge).chars().count(), MAX_TEXT_CHARS);
}

#[test]
fn prompt_spec_constructors_set_expected_modes() {
    let u = PromptSpec::unlock("Unlock", Some("Desc".into()));
    assert_eq!(
        u.mode,
        PromptMode::Password {
            masked: true,
            confirm: false,
            show_strength: false,
        }
    );
    let n = PromptSpec::new_password("Create", None);
    assert_eq!(
        n.mode,
        PromptMode::Password {
            masked: true,
            confirm: true,
            show_strength: true,
        }
    );
    let c = PromptSpec::confirm("Confirm", None);
    assert_eq!(c.mode, PromptMode::Confirm);
}
