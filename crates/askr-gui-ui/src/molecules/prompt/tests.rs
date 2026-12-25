use super::*;

fn sample_props() -> PromptProps {
    PromptProps {
        heading: "Unlock Keyring".to_owned(),
        description: Some("An application wants access to the Login keyring.".to_owned()),
        info_lines: vec!["Touch your security key if prompted.".to_owned()],
        error_banner: Some("The unlock password was incorrect.".to_owned()),
        primary_field: Some(PromptFieldProps {
            label: "Password".to_owned(),
            display_text: "********".to_owned(),
            cursor: 8,
            all_selected: false,
            focused: true,
            tag: Some("[medium]".to_owned()),
        }),
        confirm_field: Some(PromptFieldProps {
            label: "Confirm".to_owned(),
            display_text: String::new(),
            cursor: 0,
            all_selected: false,
            focused: false,
            tag: None,
        }),
        choice: Some(("Automatically unlock in the future".to_owned(), true, false)),
        identities: vec!["alice".to_owned(), "root".to_owned()],
        selected_identity: 0,
        reject_label: Some("No".to_owned()),
        reject_focused: false,
        cancel_label: Some("Cancel".to_owned()),
        cancel_focused: false,
        confirm_label: Some("Unlock".to_owned()),
        confirm_focused: false,
        hovered: Some(HitId::ConfirmButton),
        pressed: None,
    }
}

#[test]
fn prompt_renders_and_hit_tests_every_control() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let props = sample_props();

    let (frame, regions) = render_prompt(&mut engine, &tokens, &props, 1280, 720, 1.0).unwrap();
    assert_eq!(frame.width, 1280);
    assert_eq!(frame.height, 720);
    assert_eq!(frame.data.len(), 1280 * 720 * 4);
    assert!(frame.data.iter().any(|&b| b != 0));
    // Transparent backdrop by default leaves corners fully clear.
    assert_eq!(&frame.data[0..4], &[0, 0, 0, 0]);

    for expected in [
        HitId::PrimaryField,
        HitId::ConfirmField,
        HitId::Choice,
        HitId::IdentityOption(0),
        HitId::IdentityOption(1),
        HitId::RejectButton,
        HitId::CancelButton,
        HitId::ConfirmButton,
    ] {
        let region = regions
            .iter()
            .find(|r| r.id == expected)
            .unwrap_or_else(|| panic!("missing hit region {expected:?}"));
        assert_eq!(
            hit_test(
                &regions,
                region.x + region.width * 0.5,
                region.y + region.height * 0.5,
            ),
            Some(expected)
        );
    }

    // Outside the box hits nothing.
    assert_eq!(hit_test(&regions, 2.0, 2.0), None);
}

#[test]
fn prompt_renders_at_hidpi_fractional_scale_and_with_backdrop() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens {
        backdrop: [0x00, 0x00, 0x00, 0x60],
        ..ThemeTokens::default()
    };
    let mut props = sample_props();
    props.primary_field.as_mut().unwrap().all_selected = true;

    let (frame, _) = render_prompt(&mut engine, &tokens, &props, 800, 600, 1.5).unwrap();
    assert_eq!(frame.width, 1200);
    assert_eq!(frame.height, 900);
    // Backdrop fills the corner pixel.
    assert_eq!(frame.data[3], 0x60);
}

#[test]
fn actions_without_a_label_are_neither_drawn_nor_hit() {
    let mut engine = TextEngine::new();
    let mut props = sample_props();
    props.reject_label = None;
    props.cancel_label = None;

    let (_, regions) =
        render_prompt(&mut engine, &ThemeTokens::default(), &props, 1280, 720, 1.0).unwrap();
    assert!(regions.iter().any(|r| r.id == HitId::ConfirmButton));
    assert!(
        !regions
            .iter()
            .any(|r| matches!(r.id, HitId::RejectButton | HitId::CancelButton))
    );
}
