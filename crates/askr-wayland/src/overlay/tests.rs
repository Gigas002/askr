use super::*;

#[test]
fn fractional_scale_converts_preferred_units_and_guards_zero() {
    assert!((fractional_scale(120) - 1.0).abs() < 1e-6);
    assert!((fractional_scale(180) - 1.5).abs() < 1e-6);
    assert!((fractional_scale(240) - 2.0).abs() < 1e-6);
    assert!(fractional_scale(0) > 0.0);
}
