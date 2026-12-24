use super::*;

#[test]
fn width_counts_characters_not_bytes() {
    assert_eq!(Hint::new("↑", "up").width(), 4);
}

#[test]
fn an_enabled_hint_shows_its_key_in_the_key_style() {
    let [key, label] = Hint::new("q", "quit").spans();
    assert_eq!(key.content, "q");
    assert_eq!(key.style, theme::key());
    assert_eq!(label.content, " quit");
}

#[test]
fn a_disabled_hint_is_dim() {
    let [key, label] = Hint::new("q", "quit").enabled(false).spans();
    assert_eq!(key.style, theme::dim());
    assert_eq!(label.style, theme::dim());
}
