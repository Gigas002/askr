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
