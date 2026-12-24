use super::*;

#[test]
fn default_tokens_have_sane_dimensions() {
    let t = ThemeTokens::default();
    assert!(t.card_width >= 320.0);
    assert!(t.card_radius > 0.0);
    assert!(!t.font_family.is_empty());
    assert!(!t.field_font_family.is_empty());
}
