use super::*;

#[test]
fn debug_and_display_redact_secret() {
    let secret = SecretString::new("super-secret-value");
    assert!(!format!("{secret:?}").contains("super-secret"));
    assert!(!format!("{secret}").contains("super-secret"));
    assert_eq!(secret.expose(), "super-secret-value");
    assert_eq!(secret.len(), 18);
    assert!(!secret.is_empty());
}

#[test]
fn strength_scales_from_empty_to_strong() {
    assert_eq!(PasswordStrength::estimate(""), PasswordStrength::Empty);
    assert_eq!(PasswordStrength::estimate("abc"), PasswordStrength::Weak);
    assert_eq!(
        PasswordStrength::estimate("Password1"),
        PasswordStrength::Medium
    );
    assert_eq!(
        PasswordStrength::estimate("Correct-Horse-99!"),
        PasswordStrength::Strong
    );
    assert_eq!(PasswordStrength::Empty.gcr_score(), 0);
    assert_eq!(PasswordStrength::Strong.gcr_score(), 3);
    assert_eq!(PasswordStrength::Strong.ratio(), 1.0);
}
