use super::*;

#[test]
fn default_policy_allows_oo7_and_gnome_keyring_only() {
    let policy = CallerPolicy::default();
    assert!(policy.is_authorized(Some("oo7-daemon")));
    assert!(policy.is_authorized(Some("gnome-keyring-daemon")));
    assert!(policy.is_authorized(Some("oo7-daemon (deleted)")));
    assert!(!policy.is_authorized(Some("evil-app")));
    assert!(!policy.is_authorized(None));
}

#[test]
fn allow_any_caller_permits_unknown_and_missing_exe() {
    let policy = CallerPolicy {
        allowed_callers: Vec::new(),
        allow_any_caller: true,
    };
    assert!(policy.is_authorized(Some("anything")));
    assert!(policy.is_authorized(None));
}

#[test]
fn custom_allow_list_is_respected() {
    let policy = CallerPolicy {
        allowed_callers: vec!["custom-keyring".into()],
        allow_any_caller: false,
    };
    assert!(policy.is_authorized(Some("custom-keyring")));
    assert!(!policy.is_authorized(Some("oo7-daemon")));
}
