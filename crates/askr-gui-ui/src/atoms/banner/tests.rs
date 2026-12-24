use crate::atoms::canvas::{finish, new_context};

use super::*;

#[test]
fn banner_measures_and_renders() {
    let mut engine = TextEngine::new();
    let tokens = ThemeTokens::default();
    let h = measure_banner(&mut engine, &tokens, "Wrong password", 300.0);
    assert!(h > 16.0);

    let mut ctx = new_context(320, 80, 1.0).unwrap();
    let mut dc = DrawCtx {
        ctx: &mut ctx,
        engine: &mut engine,
        tokens: &tokens,
        scale: 1.0,
    };
    let drawn_h = draw_banner(
        &mut dc,
        BannerKind::Error,
        "Wrong password",
        10.0,
        10.0,
        300.0,
    );
    assert!((drawn_h - h).abs() < 0.5);
    let frame = finish(&mut ctx, engine.resources_mut());
    assert!(frame.data.iter().any(|&b| b != 0));
}
