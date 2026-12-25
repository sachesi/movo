use super::{read_cached, trim_dir};
use std::fs;
use std::time::{Duration, SystemTime};

#[test]
fn read_cached_returns_bytes_when_present_and_none_when_missing() {
    let dir = std::env::temp_dir().join(format!("movo-cache-read-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("missing.img");
    assert_eq!(read_cached(&missing), None);

    let present = dir.join("poster.img");
    fs::write(&present, b"poster-bytes").unwrap();
    assert_eq!(
        read_cached(&present).as_deref(),
        Some(b"poster-bytes".as_slice())
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn trimming_removes_the_oldest_until_it_fits() {
    let dir = std::env::temp_dir().join(format!("movo-cache-trim-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let now = SystemTime::now();
    for (name, age) in [("oldest", 300), ("middle", 200), ("newest", 100)] {
        let path = dir.join(name);
        fs::write(&path, [0; 10]).unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(now - Duration::from_secs(age)).unwrap();
    }

    trim_dir(&dir, 25);

    assert!(!dir.join("oldest").exists());
    assert!(dir.join("middle").exists());
    assert!(dir.join("newest").exists());

    let _ = fs::remove_dir_all(&dir);
}
