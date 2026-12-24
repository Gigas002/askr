use super::*;

#[test]
fn unknown_key_in_config_fails_and_names_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "not_a_valid_key = true\n").unwrap();

    let err = load_config_file(&path).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("config.toml"));
    assert!(msg.contains("not_a_valid_key"));
}

#[test]
fn missing_default_config_returns_none_while_missing_explicit_errors() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _) = discover_and_load(None, false, Some(dir.path())).unwrap();
    assert!(cfg.is_none());

    let explicit = dir.path().join("missing.toml");
    let err = discover_and_load(Some(&explicit), false, Some(dir.path())).unwrap_err();
    assert!(err.to_string().contains("missing.toml"));
}

#[test]
fn no_config_skips_broken_default_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("config.toml"), "broken = [[[\n").unwrap();
    let (cfg, _) = discover_and_load(None, true, Some(dir.path())).unwrap();
    assert!(cfg.is_none());
}
