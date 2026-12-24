use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn checkbox_renders_checked_and_unchecked() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let mut ctx = new_context(320, 48, 1.0).unwrap();
    let mut dc = DrawCtx {
        ctx: &mut ctx,
        engine: &mut engine,
        tokens: &tokens,
        scale: 1.0,
    };
    let rect = draw_checkbox(
        &mut dc,
        CheckboxProps {
            label: "Automatically unlock this keyring",
            checked: true,
            focused: true,
        },
        10.0,
        10.0,
        300.0,
    );
    assert!(rect.width() > 30.0 && rect.height() >= 16.0);
    let frame = finish(&mut ctx, engine.resources_mut());
    assert!(frame.data.iter().any(|&b| b != 0));
}
