use super::*;

#[test]
fn clamp_brightness_keeps_finite_level_above_blackout_floor() {
    assert_eq!(clamp_brightness(0.0), MIN_BRIGHTNESS);
    assert_eq!(clamp_brightness(-0.5), MIN_BRIGHTNESS);
    assert_eq!(clamp_brightness(0.65), 0.65);
    assert_eq!(clamp_brightness(1.5), 1.0);
    assert_eq!(clamp_brightness(f32::NAN), 1.0);
}

#[test]
fn level_to_raw_never_writes_zero_on_multi_step_backlights() {
    assert_eq!(level_to_raw(0.0, 4095), 41);
    assert_eq!(level_to_raw(0.0001, 10), 1);
    assert_eq!(level_to_raw(0.5, 100), 50);
    assert_eq!(level_to_raw(1.0, 4095), 4095);
    assert_eq!(level_to_raw(0.5, 1), 1);
}

#[test]
fn select_backlight_prefers_raw_over_firmware_and_skips_invalid_entries() {
    let temp = tempfile::tempdir().expect("temp dir");

    let broken = temp.path().join("zero_max");
    fs::create_dir(&broken).unwrap();
    fs::write(broken.join("type"), "raw\n").unwrap();
    fs::write(broken.join("max_brightness"), "0\n").unwrap();
    fs::write(broken.join("brightness"), "0\n").unwrap();

    let firmware = temp.path().join("acpi_video0");
    fs::create_dir(&firmware).unwrap();
    fs::write(firmware.join("type"), "firmware\n").unwrap();
    fs::write(firmware.join("max_brightness"), "100\n").unwrap();
    fs::write(firmware.join("brightness"), "40\n").unwrap();

    let raw = temp.path().join("intel_backlight");
    fs::create_dir(&raw).unwrap();
    fs::write(raw.join("type"), "raw\n").unwrap();
    fs::write(raw.join("max_brightness"), "1000\n").unwrap();
    fs::write(raw.join("brightness"), "600\n").unwrap();

    let chosen = select_backlight_device(temp.path()).expect("raw backlight selected");
    assert_eq!(chosen.name, "intel_backlight");
    assert_eq!(chosen.max, 1000);
    assert!((read_sysfs_level(&chosen).unwrap() - 0.6).abs() < 1e-6);
}
