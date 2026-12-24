use super::*;

#[test]
fn translates_navigation_control_and_unicode_keys() {
    assert_eq!(
        translate_keysym(Keysym::Escape, None, false),
        Some(KeyAction::Escape)
    );
    assert_eq!(
        translate_keysym(Keysym::Return, Some("\r"), false),
        Some(KeyAction::Enter)
    );
    assert_eq!(
        translate_keysym(Keysym::ISO_Left_Tab, None, false),
        Some(KeyAction::Tab)
    );
    assert_eq!(
        translate_keysym(Keysym::BackSpace, Some("\x08"), false),
        Some(KeyAction::Backspace)
    );
    assert_eq!(
        translate_keysym(Keysym::a, Some("\x01"), true),
        Some(KeyAction::Char('a'))
    );
    assert_eq!(
        translate_keysym(Keysym::v, Some("\x16"), true),
        Some(KeyAction::Char('v'))
    );
    assert_eq!(
        translate_keysym(Keysym::NoSymbol, Some("é"), false),
        Some(KeyAction::Char('é'))
    );
    assert_eq!(translate_keysym(Keysym::Shift_L, None, false), None);
}
