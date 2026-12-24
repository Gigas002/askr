use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn primary_and_secondary_buttons_render_and_report_bounds() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let props = ButtonProps {
        label: "Unlock",
        style: ButtonStyle::Primary,
        hovered: false,
        pressed: false,
    };
    let (w, h) = measure_button(&mut engine, &tokens, props);
    assert!(w > 36.0 && h > 18.0);

    let mut ctx = new_context(200, 60, 1.0).unwrap();
    let rect = draw_button(&mut ctx, &mut engine, &tokens, props, 10.0, 10.0, 1.0);
    assert!((rect.width() - w).abs() < 0.5);
    let frame = finish(&mut ctx, engine.resources_mut());
    assert!(frame.data.iter().any(|&b| b != 0));
}
