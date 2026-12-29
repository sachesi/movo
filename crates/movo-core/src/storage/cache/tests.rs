use super::{put_in_dir, read_cached, trim_dir, TrimPolicy, TrimTracker};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

static TEST_DIR_ID: AtomicU64 = AtomicU64::new(0);

fn fresh_test_dir(label: &str) -> PathBuf {
    let id = TEST_DIR_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("movo-cache-{label}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn read_cached_returns_bytes_when_present_and_none_when_missing() {
    let dir = fresh_test_dir("read");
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
    let dir = fresh_test_dir("trim");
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

#[test]
fn trimming_leaves_inflight_temp_files_untouched() {
    let dir = fresh_test_dir("temp-skip");
    fs::create_dir_all(&dir).unwrap();
    let now = SystemTime::now();

    let inflight = dir.join("abc.tmp-1-0");
    fs::write(&inflight, [0; 20]).unwrap();
    fs::File::options()
        .write(true)
        .open(&inflight)
        .unwrap()
        .set_modified(now - Duration::from_secs(500))
        .unwrap();

    let oldest = dir.join("oldest.img");
    fs::write(&oldest, [0; 20]).unwrap();
    fs::File::options()
        .write(true)
        .open(&oldest)
        .unwrap()
        .set_modified(now - Duration::from_secs(300))
        .unwrap();

    let newest = dir.join("newest.img");
    fs::write(&newest, [0; 20]).unwrap();
    fs::File::options()
        .write(true)
        .open(&newest)
        .unwrap()
        .set_modified(now - Duration::from_secs(100))
        .unwrap();

    trim_dir(&dir, 25);

    assert!(inflight.exists());
    assert!(!oldest.exists());
    assert!(newest.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn put_in_dir_creates_private_dir_and_owner_only_file() {
    use std::os::unix::fs::PermissionsExt;

    let dir = fresh_test_dir("perms");
    fs::create_dir_all(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();

    let tracker = TrimTracker::new();
    let policy = TrimPolicy {
        max_bytes: 1024,
        write_interval: 10,
        byte_threshold: 1024,
    };

    let path = put_in_dir(&dir, "poster.img", b"secret-poster", policy, &tracker).unwrap();

    let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
    let file_mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(dir_mode, 0o700, "directory mode was {dir_mode:o}");
    assert_eq!(file_mode, 0o600, "file mode was {file_mode:o}");
    assert_eq!(fs::read(&path).unwrap(), b"secret-poster");

    let temp_leftovers = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.starts_with("tmp-"))
        })
        .count();
    assert_eq!(temp_leftovers, 0);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn put_in_dir_auto_trims_on_write_interval() {
    let dir = fresh_test_dir("interval");
    let tracker = TrimTracker::new();
    let policy = TrimPolicy {
        max_bytes: 25,
        write_interval: 3,
        byte_threshold: 10_000,
    };
    let now = SystemTime::now();

    let first = put_in_dir(&dir, "a.img", &[1; 10], policy, &tracker).unwrap();
    fs::File::options()
        .write(true)
        .open(&first)
        .unwrap()
        .set_modified(now - Duration::from_secs(300))
        .unwrap();

    let second = put_in_dir(&dir, "b.img", &[2; 10], policy, &tracker).unwrap();
    fs::File::options()
        .write(true)
        .open(&second)
        .unwrap()
        .set_modified(now - Duration::from_secs(200))
        .unwrap();

    // Two writes have not reached the write interval yet.
    assert!(first.exists());
    assert!(second.exists());

    // Third write exceeds max_bytes (30 > 25) and hits write_interval (3).
    let third = put_in_dir(&dir, "c.img", &[3; 10], policy, &tracker).unwrap();

    assert!(!first.exists());
    assert!(second.exists());
    assert!(third.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn put_in_dir_auto_trims_on_byte_threshold() {
    let dir = fresh_test_dir("bytes");
    let tracker = TrimTracker::new();
    let policy = TrimPolicy {
        max_bytes: 30,
        write_interval: 100,
        byte_threshold: 35,
    };
    let now = SystemTime::now();

    let first = put_in_dir(&dir, "first.img", &[1; 20], policy, &tracker).unwrap();
    fs::File::options()
        .write(true)
        .open(&first)
        .unwrap()
        .set_modified(now - Duration::from_secs(300))
        .unwrap();

    // Cumulative written bytes reach 40 >= 35 on the second write, triggering trim.
    let second = put_in_dir(&dir, "second.img", &[2; 20], policy, &tracker).unwrap();

    assert!(!first.exists());
    assert!(second.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bench_cache_key_and_trim() {
    use super::ImageCache;
    use std::time::Instant;

    let urls: Vec<String> = (0..1_000)
        .map(|i| format!("https://static.hdrezka.ac/i/2025/poster_{i:06}.jpg"))
        .collect();
    let start = Instant::now();
    let mut total_len = 0usize;
    for _ in 0..20 {
        for url in &urls {
            total_len += ImageCache::key_path_in(std::path::Path::new("/tmp/cache"), url)
                .as_os_str()
                .len();
        }
    }
    let key_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert!(total_len > 0);

    let dir = fresh_test_dir("bench-trim");
    fs::create_dir_all(&dir).unwrap();
    let now = SystemTime::now();
    for i in 0..2_000u64 {
        let name = format!("poster_{i:06}.img");
        let path = dir.join(&name);
        fs::write(&path, [0u8; 16]).unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(now - Duration::from_secs(2_500 - i))
            .unwrap();
    }

    let start = Instant::now();
    for _ in 0..5 {
        trim_dir(&dir, u64::MAX);
    }
    let noop_trim_ms = start.elapsed().as_secs_f64() * 1000.0;

    let start = Instant::now();
    trim_dir(&dir, 1_500 * 16);
    let evict_trim_ms = start.elapsed().as_secs_f64() * 1000.0;

    let remaining = fs::read_dir(&dir).unwrap().count();
    assert_eq!(remaining, 1_500);
    let _ = fs::remove_dir_all(&dir);

    eprintln!("BENCH cache_key_20k: {key_ms:.3} ms");
    eprintln!("BENCH cache_trim_noop_2kx5: {noop_trim_ms:.3} ms");
    eprintln!("BENCH cache_trim_evict_2k: {evict_trim_ms:.3} ms");
}
