use super::*;

fn sample_props() -> CardProps {
    CardProps {
        heading: "Unlock Keyring".to_owned(),
        description: Some("An application wants access to the Login keyring.".to_owned()),
        info_lines: vec!["Touch your security key if prompted.".to_owned()],
        error_banner: Some("The unlock password was incorrect.".to_owned()),
        primary_field: Some(CardFieldProps {
            display_text: "••••••••".to_owned(),
            placeholder: "Password".to_owned(),
            cursor: 8,
            all_selected: false,
            focused: true,
            show_reveal: true,
            revealed: false,
        }),
        confirm_field: Some(CardFieldProps {
            display_text: String::new(),
            placeholder: "Confirm password".to_owned(),
            cursor: 0,
            all_selected: false,
            focused: false,
            show_reveal: false,
            revealed: false,
        }),
        strength: Some((0.66, StrengthLevel::Medium)),
        choice: Some(("Automatically unlock in the future".to_owned(), true, false)),
        identities: vec!["alice".to_owned(), "root".to_owned()],
        selected_identity: 0,
        cancel_label: "Cancel".to_owned(),
        confirm_label: Some("Unlock".to_owned()),
        hovered: Some(HitId::ConfirmButton),
        pressed: None,
        hints: vec![
            ("↵".to_owned(), "unlock".to_owned()),
            ("Esc".to_owned(), "cancel".to_owned()),
        ],
    }
}

#[test]
fn card_renders_full_prompt_and_hit_tests_every_control() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let props = sample_props();

    let (frame, regions) = render_card(&mut engine, &tokens, &props, 1280, 720, 1.0).unwrap();
    assert_eq!(frame.width, 1280);
    assert_eq!(frame.height, 720);
    assert_eq!(frame.data.len(), 1280 * 720 * 4);
    assert!(frame.data.iter().any(|&b| b != 0));

    // Reveal button must win over primary field at its own center.
    let reveal = regions
        .iter()
        .find(|r| r.id == HitId::RevealButton)
        .expect("reveal hit region present");
    assert_eq!(
        hit_test(
            &regions,
            reveal.x + reveal.width * 0.5,
            reveal.y + reveal.height * 0.5
        ),
        Some(HitId::RevealButton)
    );

    for expected in [
        HitId::PrimaryField,
        HitId::ConfirmField,
        HitId::Choice,
        HitId::IdentityOption(0),
        HitId::IdentityOption(1),
        HitId::CancelButton,
        HitId::ConfirmButton,
    ] {
        assert!(
            regions.iter().any(|r| r.id == expected),
            "missing hit region {expected:?}"
        );
    }

    // Outside the card hits nothing.
    assert_eq!(hit_test(&regions, 2.0, 2.0), None);
}

#[test]
fn card_renders_at_hidpi_fractional_scale() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let props = sample_props();

    let (frame, _) = render_card(&mut engine, &tokens, &props, 800, 600, 1.5).unwrap();
    assert_eq!(frame.width, 1200);
    assert_eq!(frame.height, 900);
}
