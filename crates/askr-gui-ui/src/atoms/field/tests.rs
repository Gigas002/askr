use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn field_draws_with_reveal_button_and_caret() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let mut ctx = new_context(420, 64, 1.0).unwrap();
    let mut dc = DrawCtx {
        ctx: &mut ctx,
        engine: &mut engine,
        tokens: &tokens,
        scale: 1.0,
    };
    let rects = draw_field(
        &mut dc,
        FieldProps {
            display_text: "••••••",
            placeholder: "Password",
            cursor: 6,
            all_selected: false,
            focused: true,
            show_reveal: true,
            revealed: false,
        },
        10.0,
        10.0,
        400.0,
    );
    assert!(rects.reveal_rect.is_some());
    assert!(rects.box_rect.width() == 400.0);
    let frame = finish(&mut ctx, engine.resources_mut());
    assert!(frame.data.iter().any(|&b| b != 0));
}
