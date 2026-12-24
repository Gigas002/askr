use super::*;

#[test]
fn hex_color_parses_rgb_and_rgba_and_formats_back() {
    let rgb: Color = "#12ab34".parse().unwrap();
    assert_eq!(rgb, Color::rgb(0x12, 0xab, 0x34));
    assert_eq!(rgb.to_string(), "#12ab34");

    let rgba: Color = "#470aff70".parse().unwrap();
    assert_eq!(rgba, Color::rgba(0x47, 0x0a, 0xff, 0x70));
    assert_eq!(rgba.to_string(), "#470aff70");
}

#[test]
fn invalid_hex_colors_report_input() {
    for bad in ["123456", "#12345", "#zzzzzz", "#123456789"] {
        let err = bad.parse::<Color>().unwrap_err();
        assert!(err.to_string().contains(bad));
    }
}

#[test]
fn theme_overrides_apply_and_reject_out_of_range_values() {
    let overrides = ThemeOverrides {
        width: Some(520.0),
        backdrop: Some(Color::rgba(0, 0, 0, 0x90)),
        hidden_char: Some("•".into()),
        ..ThemeOverrides::default()
    };
    let theme = Theme::default().apply_overrides(overrides).unwrap();
    assert_eq!(theme.width, 520.0);
    assert_eq!(theme.backdrop.a, 0x90);
    assert_eq!(theme.hidden_char, "•");

    let bad = ThemeOverrides {
        width: Some(50.0),
        ..ThemeOverrides::default()
    };
    let err = Theme::default().apply_overrides(bad).unwrap_err();
    assert!(err.to_string().contains("width"));

    let empty_font = ThemeOverrides {
        font_family: Some("   ".into()),
        ..ThemeOverrides::default()
    };
    assert!(Theme::default().apply_overrides(empty_font).is_err());

    let bad_mask = ThemeOverrides {
        hidden_char: Some("12345".into()),
        ..ThemeOverrides::default()
    };
    assert!(Theme::default().apply_overrides(bad_mask).is_err());
}
