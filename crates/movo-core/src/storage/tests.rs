use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_saved_file_is_readable_only_by_its_owner() {
    let dir = std::env::temp_dir().join(format!("movo-storage-{}", std::process::id()));
    let path = dir.join("watch_history.json");
    save_json(&path, &vec!["private"]).unwrap();

    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "saved as {mode:o}");

    let mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o700, "directory created as {mode:o}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_directory_left_open_is_closed() {
    let dir = std::env::temp_dir().join(format!("movo-open-dir-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();

    create_private_dir(&dir).unwrap();

    let mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o700, "left as {mode:o}");
    let _ = fs::remove_dir_all(&dir);
}

/// A half-written account file has to be reported rather than read as an
/// empty one: silently defaulting would overwrite the rest of it on save.
#[test]
fn a_corrupt_file_is_reported_instead_of_defaulted() {
    let dir = std::env::temp_dir().join(format!("movo-corrupt-{}", std::process::id()));
    let path = dir.join("search_history.json");
    fs::create_dir_all(&dir).unwrap();
    fs::write(&path, "{").unwrap();

    assert!(load_json_checked::<Vec<String>>(&path).is_err());
    assert!(load_json::<Vec<String>>(&path).is_none());
    assert!(load_json_checked::<Vec<String>>(&dir.join("absent.json"))
        .unwrap()
        .is_none());

    let _ = fs::remove_dir_all(&dir);
}
