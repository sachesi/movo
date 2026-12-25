use super::validate_image_header;

fn minimal_png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R',
    ];
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
    bytes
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
