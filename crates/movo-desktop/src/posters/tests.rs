use super::validate_image_header;
use std::io::Write;
use std::time::{Duration, Instant};

fn minimal_png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R',
    ];
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
    bytes
}

// Valid 1x1 RGB PNG generated with standard zlib deflate and valid CRCs.
const VALID_1X1_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08, 0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

#[cfg(target_os = "linux")]
fn defunct_loader_children() -> Vec<u32> {
    let my_pid = std::process::id();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut zombies = Vec::new();
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(status) = std::fs::read_to_string(entry.path().join("status")) else {
            continue;
        };
        let mut name = "";
        let mut state = "";
        let mut ppid = 0_u32;
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("Name:\t") {
                name = rest.trim();
            } else if let Some(rest) = line.strip_prefix("State:\t") {
                state = rest.trim();
            } else if let Some(rest) = line.strip_prefix("PPid:\t") {
                ppid = rest.trim().parse().unwrap_or(0);
            }
        }
        if ppid == my_pid && state.starts_with('Z') && name.contains("meridian-pictur") {
            zombies.push(pid);
        }
    }
    zombies
}

#[test]
fn refuses_non_images_and_oversized_headers() {
    assert!(validate_image_header(b"<html>blocked</html>").is_none());
    assert!(validate_image_header(&minimal_png(100_000, 100_000)).is_none());
    assert_eq!(
        validate_image_header(&minimal_png(200, 300)),
        Some((200, 300))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn picture_loader_finishes_and_cancels_without_leaving_zombies() {
    if !meridian_picture::loader().is_file() {
        return;
    }
    let mut file = tempfile::NamedTempFile::new().expect("temp png");
    file.write_all(VALID_1X1_PNG).expect("write png");
    let path = file.path().to_path_buf();

    crate::runtime::runtime().block_on(async move {
        let picture = meridian_picture::load_drawn(&path, Some(64), None)
            .await
            .expect("decode 1x1 png");
        assert_eq!((picture.width, picture.height), (1, 1));

        // Cancel a burst of in-flight loads immediately to verify kill_on_drop + reaper cleanup.
        for _ in 0..4 {
            let fut = meridian_picture::load_drawn(&path, Some(64), None);
            let _ = tokio::time::timeout(Duration::from_millis(1), fut).await;
        }
    });

    let deadline = Instant::now() + Duration::from_secs(2);
    while !defunct_loader_children().is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        defunct_loader_children().is_empty(),
        "unreaped meridian-picture-loader zombies: {:?}",
        defunct_loader_children()
    );
}
