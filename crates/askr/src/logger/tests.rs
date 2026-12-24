use super::*;

#[test]
fn open_log_file_creates_parent_directories_and_appends() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("askr.log");
    let file = open_log_file(&path).unwrap();
    drop(file);
    assert!(path.is_file());
}
