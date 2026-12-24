use vello_cpu::Resources;

use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn strength_bar_renders_colored_fill() {
    let tokens = ThemeTokens::default();
    let mut ctx = new_context(200, 16, 1.0).unwrap();
    let mut res = Resources::new();
    draw_strength_bar(
        &mut ctx,
        &tokens,
        0.75,
        StrengthLevel::Strong,
        4.0,
        4.0,
        192.0,
    );
    let frame = finish(&mut ctx, &mut res);
    assert!(frame.data.iter().any(|&b| b != 0));
}
