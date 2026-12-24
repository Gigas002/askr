use crate::atoms::canvas::{finish, new_context};
use crate::atoms::text::TextEngine;
use crate::tokens::ThemeTokens;

use super::*;

#[test]
fn hints_render_within_bounds() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let mut ctx = new_context(260, 32, 1.0).unwrap();
    let items = vec![
        ("↵".to_owned(), "unlock".to_owned()),
        ("Esc".to_owned(), "cancel".to_owned()),
    ];
    let mut dc = DrawCtx {
        ctx: &mut ctx,
        engine: &mut engine,
        tokens: &tokens,
        scale: 1.0,
    };
    draw_hints(&mut dc, &items, 8.0, 16.0, 250.0);
    let frame = finish(&mut ctx, engine.resources_mut());
    assert!(frame.data.iter().any(|&b| b != 0));
}
