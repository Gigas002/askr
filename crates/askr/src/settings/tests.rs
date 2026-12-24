use super::*;

#[test]
fn cli_overrides_config_which_overrides_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let theme_path = dir.path().join("theme.toml");
    std::fs::write(&theme_path, "card_width = 500.0\n").unwrap();

    let file = FileConfig {
        theme: Some(PathBuf::from("theme.toml")),
        timeout_secs: Some(60),
        log_level: Some("warn".into()),
        ..FileConfig::default()
    };
    let common = CommonArgs {
        timeout: Some(90),
        ..CommonArgs::default()
    };

    let resolved = resolve(
        &common,
        &BinaryOverrides::default(),
        Some(file),
        Some(dir.path()),
    )
    .unwrap();
    assert_eq!(resolved.timeout, Duration::from_secs(90));
    assert_eq!(resolved.log_level, LogLevel::Warn);
    assert_eq!(resolved.theme.card_width, 500.0);
}

#[test]
fn rejects_out_of_range_timeout_retries_and_bad_object_path() {
    let bad_timeout = CommonArgs {
        timeout: Some(0),
        ..CommonArgs::default()
    };
    assert!(resolve(&bad_timeout, &BinaryOverrides::default(), None, None).is_err());

    let bad_retries = BinaryOverrides {
        polkit_max_retries: Some(99),
        ..BinaryOverrides::default()
    };
    assert!(resolve(&CommonArgs::default(), &bad_retries, None, None).is_err());

    let bad_path = BinaryOverrides {
        polkit_object_path: Some("relative/path".into()),
        ..BinaryOverrides::default()
    };
    assert!(resolve(&CommonArgs::default(), &bad_path, None, None).is_err());
}
