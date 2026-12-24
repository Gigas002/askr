use super::*;

#[test]
fn invalid_surface_size_names_dimensions() {
    let err = RenderError::InvalidSurfaceSize {
        width: 0,
        height: 400,
        scale: "1.00".into(),
    };
    let msg = err.to_string();
    assert!(msg.contains("0x400"));
    assert!(msg.contains("1.00"));
}
