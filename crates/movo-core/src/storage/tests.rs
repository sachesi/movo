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

#[test]
fn load_json_checked_enforces_byte_limit() {
    let dir = std::env::temp_dir().join(format!("movo-bounded-json-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");

    let exact_path = dir.join("exact.json");
    let exact_body = r#"["ok"]"#;
    fs::write(&exact_path, exact_body).expect("write exact json");
    let loaded: Option<Vec<String>> =
        load_json_checked_with_limit(&exact_path, exact_body.len() as u64)
            .expect("exact-limit file should load");
    assert_eq!(loaded, Some(vec!["ok".to_owned()]));

    let over_small_err =
        load_json_checked_with_limit::<Vec<String>>(&exact_path, (exact_body.len() - 1) as u64)
            .expect_err("file exceeding custom limit must fail");
    assert!(
        matches!(
            over_small_err,
            StorageError::Read { ref source, .. } if source.kind() == std::io::ErrorKind::InvalidData
        ),
        "expected Read(InvalidData), got {over_small_err:?}"
    );

    let oversized_path = dir.join("oversized.json");
    let file = fs::File::create(&oversized_path).expect("create oversized file");
    file.set_len(MAX_JSON_FILE_BYTES + 1)
        .expect("grow oversized sparse file");
    drop(file);

    let over_default_err = load_json_checked::<Vec<String>>(&oversized_path)
        .expect_err("file exceeding MAX_JSON_FILE_BYTES must fail");
    assert!(
        matches!(
            over_default_err,
            StorageError::Read { ref source, .. } if source.kind() == std::io::ErrorKind::InvalidData
        ),
        "expected Read(InvalidData) before JSON parse, got {over_default_err:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_json_round_trips_atomically_and_leaves_no_temp_files() {
    let dir = std::env::temp_dir().join(format!("movo-atomic-save-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join("settings.json");

    save_json(&path, &vec!["first", "second"]).expect("save_json");
    let loaded: Option<Vec<String>> = load_json_checked(&path).expect("load_json_checked");
    assert_eq!(loaded, Some(vec!["first".to_owned(), "second".to_owned()]));

    let entries: Vec<_> = fs::read_dir(&dir)
        .expect("read dir")
        .map(|entry| entry.expect("dir entry").file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("settings.json")]);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn create_private_file_refuses_preexisting_path() {
    let dir = std::env::temp_dir().join(format!("movo-private-excl-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("existing.tmp");
    fs::write(&path, b"occupied").expect("write existing file");

    let err = create_private_file(&path).expect_err("must refuse preexisting temp path");
    assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);

    let _ = fs::remove_dir_all(&dir);
}
