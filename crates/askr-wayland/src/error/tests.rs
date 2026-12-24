use super::*;

#[test]
fn missing_global_error_names_protocol() {
    let err = WaylandError::MissingGlobal {
        global: "zwlr_layer_shell_v1",
        detail: "not advertised".into(),
    };
    let msg = err.to_string();
    assert!(msg.contains("zwlr_layer_shell_v1"));
    assert!(msg.contains("not advertised"));
}
