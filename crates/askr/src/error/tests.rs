use super::*;

#[test]
fn config_errors_map_to_exit_code_2_and_runtime_errors_to_1() {
    let cfg = FrontendError::InvalidSetting {
        key: "timeout_secs",
        reason: "must be >= 1".into(),
    };
    assert_eq!(cfg.exit_code(), ExitCode::from(2));
    assert!(cfg.to_string().contains("timeout_secs"));

    let wl = FrontendError::Wayland(WaylandError::Connect("no WAYLAND_DISPLAY".into()));
    assert_eq!(wl.exit_code(), ExitCode::from(1));
}
