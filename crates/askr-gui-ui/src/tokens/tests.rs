use super::*;

#[test]
fn default_tokens_have_sane_geometry_and_non_empty_font() {
    let tokens = ThemeTokens::default();
    assert!(tokens.width >= 240.0);
    assert!(tokens.font_size > 0.0);
    assert!(tokens.title_size >= tokens.font_size);
    assert!(!tokens.font_family.trim().is_empty());
}
