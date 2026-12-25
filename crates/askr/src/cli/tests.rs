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

#[test]
fn pinentry_accepts_the_options_of_other_pinentries() {
    let pe = PinentryCli::try_parse_from([
        "askr-pinentry",
        "--display",
        ":0",
        "--ttyname=/dev/pts/1",
        "--lc-ctype",
        "en_US.UTF-8",
        "-g",
        "--timeout",
        "30",
    ])
    .unwrap();
    assert_eq!(pe.ignored.display.as_deref(), Some(":0"));
    assert!(pe.ignored.no_global_grab);
    assert_eq!(pe.common.timeout, Some(30));
}
