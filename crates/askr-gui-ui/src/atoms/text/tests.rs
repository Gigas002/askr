use super::*;

#[test]
fn text_layout_measures_and_wraps() {
    let mut engine = TextEngine::new();
    let single = engine.layout(
        "Hello askr",
        "Sans",
        16.0,
        FontWeight::NORMAL,
        [255, 255, 255, 255],
        None,
    );
    assert!(single.height() > 0.0);

    let wrapped = engine.layout(
        "A longer description string that should wrap onto multiple lines inside a narrow box",
        "Sans",
        14.0,
        FontWeight::NORMAL,
        [255, 255, 255, 255],
        Some(120.0),
    );
    assert!(wrapped.height() >= single.height());
    assert_eq!(
        engine.measure_prefix_width("hello", 0, "Monospace", 14.0),
        0.0
    );
}

#[test]
fn repeated_asterisks_keep_identical_glyph_and_baseline_without_ligatures() {
    let mut engine = TextEngine::new();
    let layout = engine.layout(
        "***",
        "CaskaydiaCove Nerd Font Mono, DejaVu Sans Mono, Monospace",
        14.0,
        FontWeight::NORMAL,
        [255, 255, 255, 255],
        None,
    );
    let glyphs: Vec<(u32, f32)> = layout
        .lines()
        .flat_map(|line| line.items())
        .filter_map(|item| match item {
            PositionedLayoutItem::GlyphRun(run) => Some(run),
            PositionedLayoutItem::InlineBox(_) => None,
        })
        .flat_map(|run| run.positioned_glyphs().map(|g| (g.id, g.y)))
        .collect();
    assert_eq!(glyphs.len(), 3);
    assert!(
        glyphs
            .iter()
            .all(|&(id, y)| id == glyphs[0].0 && (y - glyphs[0].1).abs() < 1e-4),
        "expected identical glyph id and y for '***', got {glyphs:?}"
    );
}
