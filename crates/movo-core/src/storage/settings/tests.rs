use super::AppSettings;
use std::fs;

#[test]
fn an_unreadable_file_is_kept_rather_than_replaced() {
    let dir = std::env::temp_dir().join(format!("movo-settings-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    fs::write(&path, "{\"theme\": \"dark\",").unwrap();

    let settings = AppSettings::load_from(&path);

    assert_eq!(settings.theme, "system");
    assert!(!path.exists());
    assert_eq!(
        fs::read_to_string(dir.join("settings.json.unreadable")).unwrap(),
        "{\"theme\": \"dark\","
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn old_settings_keep_new_defaults() {
    let settings: AppSettings = serde_json::from_str(
            r#"{"default_quality":"1080p","external_player":"mpv","preferred_translators":[],"user_id":null}"#,
        )
        .unwrap();

    assert!(!settings.sort_voices);
    assert_eq!(settings.theme, "system");
    assert_eq!(settings.initial_view, "home");
    assert_eq!(settings.external_player, "mpv");
}

#[test]
fn saving_preferences_preserves_disk_user_id() {
    let dir = std::env::temp_dir().join(format!("movo-prefs-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");

    let signed_in = AppSettings {
        user_id: Some("494969".to_string()),
        ..AppSettings::default()
    };
    super::super::save_json(&path, &signed_in).unwrap();

    let stale_ui_copy = AppSettings {
        theme: "dark".to_string(),
        user_id: None,
        ..AppSettings::default()
    };
    stale_ui_copy.save_preferences_to(&path).unwrap();

    let reloaded = AppSettings::load_from(&path);
    assert_eq!(reloaded.theme, "dark");
    assert_eq!(reloaded.user_id.as_deref(), Some("494969"));
    let _ = fs::remove_dir_all(&dir);
}
