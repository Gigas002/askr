use clap::Parser;

use super::*;

#[test]
fn parses_demo_keyring_and_polkit_flags() {
    let demo = DemoCli::try_parse_from(["askr-demo", "--mode", "new", "--timeout", "45"]).unwrap();
    assert_eq!(demo.mode, DemoMode::New);
    assert_eq!(demo.common.timeout, Some(45));

    let kr =
        KeyringCli::try_parse_from(["askr-keyring", "--no-config", "--allow-any-caller"]).unwrap();
    assert!(kr.common.no_config);
    assert!(kr.allow_any_caller);

    let pk = PolkitCli::try_parse_from(["askr-polkit", "--max-retries", "5"]).unwrap();
    assert_eq!(pk.max_retries, Some(5));
}

#[test]
fn config_and_no_config_conflict() {
    assert!(DemoCli::try_parse_from(["askr-demo", "--config", "a.toml", "--no-config"]).is_err());
}
