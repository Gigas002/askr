use super::*;

#[test]
fn reads_both_single_and_double_wrapped_variants() {
    let mut props = HashMap::new();
    // Single-wrapped (oo7-daemon)
    props.insert(
        "message".to_owned(),
        OwnedVariant::try_from(Variant::new("Unlock Login")).unwrap(),
    );
    props.insert(
        "password-new".to_owned(),
        OwnedVariant::try_from(Variant::new(true)).unwrap(),
    );
    // Double-wrapped (gnome-keyring-daemon / libgcr)
    props.insert(
        "description".to_owned(),
        nested_variant(Variant::new("App wants access")),
    );
    props.insert(
        "choice-chosen".to_owned(),
        nested_variant(Variant::new(true)),
    );

    assert_eq!(
        read_string(&props, "message").as_deref(),
        Some("Unlock Login")
    );
    assert_eq!(
        read_string(&props, "description").as_deref(),
        Some("App wants access")
    );
    assert!(read_bool(&props, "password-new"));
    assert!(read_bool(&props, "choice-chosen"));
    assert!(!read_bool(&props, "missing"));
}

#[test]
fn reply_properties_wrap_nested_variants_and_omit_absent_fields() {
    let props = reply_properties(Some(2), Some(true));
    assert_eq!(props.len(), 2);
    assert!(read_bool(&props, "choice-chosen"));

    let empty = reply_properties(None, None);
    assert!(empty.is_empty());
}

#[test]
fn build_spec_sanitizes_fields_and_applies_defaults() {
    let mut props = HashMap::new();
    props.insert(
        "title".to_owned(),
        OwnedVariant::try_from(Variant::new("Create Keyring\x07")).unwrap(),
    );
    props.insert(
        "warning".to_owned(),
        OwnedVariant::try_from(Variant::new("\x1b[31mIncorrect password\x1b[0m")).unwrap(),
    );
    let spec = build_spec(
        &props,
        PromptMode::Password {
            masked: true,
            confirm: true,
            show_strength: true,
        },
    );
    assert_eq!(spec.heading, "Create Keyring");
    assert_eq!(spec.warning.as_deref(), Some("Incorrect password"));
    assert_eq!(spec.continue_label, "Create");
    assert_eq!(spec.cancel_label, "Cancel");
}

#[test]
fn shared_cleanup_cancels_active_prompt_and_removes_session() {
    let shared = Shared::new();
    let key = (
        ":1.42".to_owned(),
        "/org/gnome/keyring/Prompt/p0".to_owned(),
    );
    let cancel = CancelToken::new();

    shared
        .sessions
        .lock()
        .unwrap()
        .insert(key.clone(), GcrSecretExchange::generate());
    shared
        .active
        .lock()
        .unwrap()
        .insert(key.clone(), cancel.clone());

    shared.cleanup_caller(":1.99");
    assert!(!cancel.is_cancelled());

    shared.cleanup_caller(":1.42");
    assert!(cancel.is_cancelled());
    assert!(shared.sessions.lock().unwrap().is_empty());
    assert!(shared.active.lock().unwrap().is_empty());
}
