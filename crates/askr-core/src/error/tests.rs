use super::*;

#[test]
fn invalid_color_error_names_its_input() {
    let err = CoreError::InvalidColor {
        input: "not-a-color".into(),
        reason: "must start with '#'",
    };
    let msg = err.to_string();
    assert!(msg.contains("not-a-color"));
    assert!(msg.contains("must start with '#'"));
}

#[test]
fn invalid_theme_value_names_field_and_reason() {
    let err = CoreError::InvalidThemeValue {
        field: "card_width",
        reason: "must be between 240 and 1200".into(),
    };
    let msg = err.to_string();
    assert!(msg.contains("card_width"));
    assert!(msg.contains("240"));
}
