use super::*;

#[test]
fn hardening_error_names_step() {
    let err = AppError::Hardening {
        step: "PR_SET_DUMPABLE",
        source: std::io::Error::from_raw_os_error(1),
    };
    let msg = err.to_string();
    assert!(msg.contains("PR_SET_DUMPABLE"));
}
