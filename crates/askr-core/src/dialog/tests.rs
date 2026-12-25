use super::*;

fn key(code: KeyCode) -> DialogEvent {
    DialogEvent::Key {
        code,
        modifiers: Modifiers::default(),
    }
}

fn ctrl(c: char) -> DialogEvent {
    DialogEvent::Key {
        code: KeyCode::Char(c),
        modifiers: Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    }
}

#[test]
fn typing_editing_and_submitting_unlock_password() {
    let mut dialog = DialogState::new(PromptSpec::unlock("Unlock Keyring", None));
    for c in "p@ss".chars() {
        assert_eq!(dialog.handle(key(KeyCode::Char(c))), DialogCommand::Redraw);
    }
    // Masked by default
    let vm = dialog.view_model();
    assert_eq!(vm.primary_field.as_ref().unwrap().display_text, "****");
    assert_eq!(vm.primary_field.as_ref().unwrap().cursor, 4);

    // Custom empty mask hides password length completely
    let hidden = dialog.view_model_with_mask("");
    assert_eq!(hidden.primary_field.as_ref().unwrap().display_text, "");
    assert_eq!(hidden.primary_field.as_ref().unwrap().cursor, 0);

    // Ctrl+R toggles reveal to show plaintext
    assert_eq!(dialog.handle(ctrl('r')), DialogCommand::Redraw);
    assert_eq!(
        dialog
            .view_model()
            .primary_field
            .as_ref()
            .unwrap()
            .display_text,
        "p@ss"
    );

    // Move left, backspace, type replacement
    dialog.handle(key(KeyCode::Left));
    dialog.handle(key(KeyCode::Backspace));
    dialog.handle(key(KeyCode::Char('5')));

    assert_eq!(
        dialog.handle(key(KeyCode::Enter)),
        DialogCommand::Complete(PromptOutcome::Submitted {
            secret: Some(SecretString::new("p@5s")),
            choice: false,
        })
    );
}

#[test]
fn new_password_checks_confirmation_match_and_updates_strength() {
    let mut dialog = DialogState::new(PromptSpec::new_password("New Keyring", None));
    dialog.handle(DialogEvent::Paste("Strong-Pass-99!".into()));

    let strength = dialog.view_model().strength.unwrap();
    assert_eq!(strength, PasswordStrength::Strong);

    // Enter while confirm is empty moves focus to confirm field
    assert_eq!(dialog.handle(key(KeyCode::Enter)), DialogCommand::Redraw);
    assert_eq!(dialog.focus(), FocusTarget::ConfirmField);

    // Typing a mismatched confirm triggers mismatch banner
    dialog.handle(DialogEvent::Paste("Different".into()));
    assert_eq!(dialog.handle(key(KeyCode::Enter)), DialogCommand::Redraw);
    assert_eq!(
        dialog.view_model().error_banner.as_deref(),
        Some("Passwords do not match.")
    );

    // Ctrl+U clears confirm, typing the matching secret succeeds
    dialog.handle(ctrl('u'));
    dialog.handle(DialogEvent::Paste("Strong-Pass-99!".into()));
    assert_eq!(
        dialog.handle(key(KeyCode::Enter)),
        DialogCommand::Complete(PromptOutcome::Submitted {
            secret: Some(SecretString::new("Strong-Pass-99!")),
            choice: false,
        })
    );
}

#[test]
fn escape_and_external_cancel_return_cancelled() {
    let mut dialog = DialogState::new(PromptSpec::unlock("Unlock", None));
    assert_eq!(
        dialog.handle(key(KeyCode::Escape)),
        DialogCommand::Complete(PromptOutcome::Cancelled)
    );

    let mut dialog2 = DialogState::new(PromptSpec::confirm("Confirm", None));
    assert_eq!(
        dialog2.handle(DialogEvent::CancelExternal),
        DialogCommand::Complete(PromptOutcome::Cancelled)
    );
}

#[test]
fn checkbox_and_multi_identity_switching_work() {
    let mut spec = PromptSpec::unlock("Authentication required", None);
    spec.choice_label = Some("Remember".into());
    spec.identities = vec![
        IdentityOption {
            index: 0,
            uid: 1000,
            username: "alice".into(),
        },
        IdentityOption {
            index: 1,
            uid: 0,
            username: "root".into(),
        },
    ];
    let mut dialog = DialogState::new(spec);
    assert_eq!(dialog.view_model().identities.len(), 2);

    // Switch identity via pointer click
    assert_eq!(
        dialog.handle(DialogEvent::PointerDown(Some(HitTarget::IdentityOption(1)))),
        DialogCommand::Complete(PromptOutcome::SwitchIdentity(1))
    );
    assert_eq!(dialog.view_model().selected_identity, 1);

    // Toggle checkbox and confirm
    dialog.handle(DialogEvent::PointerDown(Some(HitTarget::Choice)));
    dialog.handle(DialogEvent::PointerDown(Some(HitTarget::PrimaryField)));
    dialog.handle(DialogEvent::Paste("secret".into()));
    assert_eq!(
        dialog.handle(key(KeyCode::Enter)),
        DialogCommand::Complete(PromptOutcome::Submitted {
            secret: Some(SecretString::new("secret")),
            choice: true,
        })
    );
}

#[test]
fn pam_conversation_transitions_between_waiting_info_error_and_prompt() {
    let mut spec = PromptSpec::unlock("Authentication required", Some("Run sudo".into()));
    spec.mode = PromptMode::Waiting;
    let mut dialog = DialogState::new(spec);
    assert!(dialog.view_model().primary_field.is_none());
    assert!(dialog.view_model().confirm_label.is_none());

    dialog.push_info("Touch your security key");
    assert_eq!(
        dialog.view_model().info_lines,
        vec!["Touch your security key".to_owned()]
    );

    dialog.set_pam_request(false, "Password: ");
    assert_eq!(
        dialog.view_model().primary_field.as_ref().unwrap().label,
        "Password"
    );
    dialog.set_error("Sorry, try again.");
    assert_eq!(
        dialog.view_model().error_banner.as_deref(),
        Some("Sorry, try again.")
    );

    dialog.set_waiting();
    assert!(dialog.view_model().primary_field.is_none());
}

#[test]
fn reject_button_is_distinct_from_cancel_by_keyboard_and_pointer() {
    let spec = PromptSpec {
        reject_label: Some("No".into()),
        ..PromptSpec::confirm("Trust this CA?", None)
    };
    let mut dialog = DialogState::new(spec.clone());
    assert_eq!(dialog.view_model().reject_label.as_deref(), Some("No"));

    let mut order = Vec::new();
    for _ in 0..3 {
        order.push(dialog.focus());
        dialog.handle(key(KeyCode::Tab));
    }
    assert_eq!(
        order,
        [
            FocusTarget::ConfirmButton,
            FocusTarget::RejectButton,
            FocusTarget::CancelButton,
        ]
    );

    for press in [KeyCode::Enter, KeyCode::Space] {
        let mut dialog = DialogState::new(spec.clone());
        dialog.handle(key(KeyCode::Tab));
        assert_eq!(
            dialog.handle(key(press)),
            DialogCommand::Complete(PromptOutcome::Rejected)
        );
    }

    let mut dialog = DialogState::new(spec.clone());
    dialog.handle(DialogEvent::PointerDown(Some(HitTarget::RejectButton)));
    assert_eq!(
        dialog.handle(DialogEvent::PointerUp(Some(HitTarget::RejectButton))),
        DialogCommand::Complete(PromptOutcome::Rejected)
    );

    let mut dialog = DialogState::new(spec);
    assert_eq!(
        dialog.handle(key(KeyCode::Escape)),
        DialogCommand::Complete(PromptOutcome::Cancelled)
    );
}

#[test]
fn reject_label_is_only_offered_when_confirming() {
    let mut dialog = DialogState::new(PromptSpec {
        reject_label: Some("No".into()),
        ..PromptSpec::unlock("Unlock", None)
    });
    assert_eq!(dialog.view_model().reject_label, None);
    dialog.handle(key(KeyCode::Tab));
    assert_eq!(dialog.focus(), FocusTarget::CancelButton);
}

#[test]
fn message_has_a_single_button() {
    let mut dialog = DialogState::new(PromptSpec::message("Note", Some("Use the keypad".into())));
    let vm = dialog.view_model();
    assert_eq!(vm.confirm_label.as_deref(), Some("OK"));
    assert_eq!(vm.cancel_label, None);
    assert!(vm.primary_field.is_none());

    dialog.handle(key(KeyCode::Tab));
    assert_eq!(dialog.focus(), FocusTarget::ConfirmButton);
    assert_eq!(
        dialog.handle(key(KeyCode::Enter)),
        DialogCommand::Complete(PromptOutcome::Submitted {
            secret: None,
            choice: false,
        })
    );
}

#[test]
fn focus_cancel_makes_enter_cancel() {
    let mut dialog = DialogState::new(PromptSpec {
        focus_cancel: true,
        ..PromptSpec::confirm("Delete key?", None)
    });
    assert_eq!(
        dialog.handle(key(KeyCode::Enter)),
        DialogCommand::Complete(PromptOutcome::Cancelled)
    );
}

#[test]
fn mismatch_shows_the_message_of_the_spec() {
    let mut dialog = DialogState::new(PromptSpec {
        mismatch_message: "does not match - try again".into(),
        ..PromptSpec::new_password("New", None)
    });
    dialog.handle(key(KeyCode::Char('a')));
    dialog.handle(key(KeyCode::Enter));
    dialog.handle(key(KeyCode::Char('b')));
    dialog.handle(key(KeyCode::Enter));
    assert_eq!(
        dialog.view_model().error_banner.as_deref(),
        Some("does not match - try again")
    );
}
