use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use zbus::blocking::Connection;
use zbus::zvariant::{OwnedValue, Value};

const SYSFS_BACKLIGHT_DIR: &str = "/sys/class/backlight";
pub const MIN_BRIGHTNESS: f32 = 0.01;

const MERIDIAN_DEST: &str = "io.github.meridian_de.Daemon";
const MERIDIAN_PATH: &str = "/io/github/meridian_de/Brightness";
const MERIDIAN_IFACE: &str = "io.github.meridian_de.Brightness";

const GNOME_DEST: &str = "org.gnome.SettingsDaemon.Power";
const GNOME_PATH: &str = "/org/gnome/SettingsDaemon/Power";
const GNOME_IFACE: &str = "org.gnome.SettingsDaemon.Power.Screen";

const KDE_DEST: &str = "org.kde.Solid.PowerManagement";
const KDE_PATH: &str = "/org/kde/Solid/PowerManagement/Actions/BrightnessControl";
const KDE_IFACE: &str = "org.kde.Solid.PowerManagement.Actions.BrightnessControl";

const LOGIND_DEST: &str = "org.freedesktop.login1";
const LOGIND_PATH: &str = "/org/freedesktop/login1/session/auto";
const LOGIND_IFACE: &str = "org.freedesktop.login1.Session";

const DBUS_PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";

#[derive(Default)]
struct WorkerState {
    pending_set: Option<f32>,
    refresh: bool,
    closed: bool,
}

/// Asynchronous display backlight controller backed by desktop D-Bus services.
///
/// Coalesces rapid gesture updates so only the latest brightness level is sent
/// over D-Bus without blocking the UI thread.
pub struct BrightnessController {
    shared: Arc<(Mutex<WorkerState>, Condvar)>,
}

impl BrightnessController {
    pub fn start(on_sync: impl Fn(Option<f32>) + Send + 'static) -> Self {
        let shared = Arc::new((Mutex::new(WorkerState::default()), Condvar::new()));
        let worker_shared = Arc::clone(&shared);
        if let Err(error) = thread::Builder::new()
            .name("movo-brightness".into())
            .spawn(move || run_worker(worker_shared, on_sync))
        {
            tracing::warn!("failed to spawn brightness worker: {error}");
        }
        Self { shared }
    }

    pub fn set(&self, level: f32) {
        let clamped = clamp_brightness(level);
        let (lock, condvar) = &*self.shared;
        let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
        state.pending_set = Some(clamped);
        condvar.notify_one();
    }

    pub fn request_refresh(&self) {
        let (lock, condvar) = &*self.shared;
        let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
        state.refresh = true;
        condvar.notify_one();
    }
}

impl Drop for BrightnessController {
    fn drop(&mut self) {
        let (lock, condvar) = &*self.shared;
        let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
        state.closed = true;
        condvar.notify_one();
    }
}

pub fn clamp_brightness(level: f32) -> f32 {
    if !level.is_finite() {
        return 1.0;
    }
    level.clamp(MIN_BRIGHTNESS, 1.0)
}

enum Backend {
    Meridian(Connection),
    Gnome(Connection),
    Kde {
        conn: Connection,
        max: i32,
    },
    Logind {
        conn: Connection,
        device: BacklightDevice,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BacklightDevice {
    name: String,
    dir: PathBuf,
    max: u32,
}

impl Backend {
    fn probe() -> Option<(Self, f32)> {
        if let Ok(session) = Connection::session() {
            if let Some(found) = probe_meridian(&session) {
                return Some(found);
            }
            if let Some(found) = probe_gnome(&session) {
                return Some(found);
            }
            if let Some(found) = probe_kde(&session) {
                return Some(found);
            }
        }
        probe_logind(Path::new(SYSFS_BACKLIGHT_DIR))
    }

    fn read(&self) -> Option<f32> {
        match self {
            Self::Meridian(conn) => {
                let level: f64 = get_property(
                    conn,
                    MERIDIAN_DEST,
                    MERIDIAN_PATH,
                    MERIDIAN_IFACE,
                    "Brightness",
                )?;
                Some(clamp_brightness(level as f32))
            }
            Self::Gnome(conn) => {
                let pct: i32 =
                    get_property(conn, GNOME_DEST, GNOME_PATH, GNOME_IFACE, "Brightness")?;
                (pct >= 0).then(|| clamp_brightness(pct as f32 / 100.0))
            }
            Self::Kde { conn, max } => {
                let raw = call_kde_i32(conn, "brightness")?;
                (*max > 0 && raw >= 0).then(|| clamp_brightness(raw as f32 / *max as f32))
            }
            Self::Logind { device, .. } => read_sysfs_level(device),
        }
    }

    fn write(&self, level: f32) -> Result<(), String> {
        let clamped = clamp_brightness(level);
        match self {
            Self::Meridian(conn) => conn
                .call_method(
                    Some(MERIDIAN_DEST),
                    MERIDIAN_PATH,
                    Some(MERIDIAN_IFACE),
                    "SetBrightness",
                    &(f64::from(clamped),),
                )
                .map(drop)
                .map_err(|e| e.to_string()),
            Self::Gnome(conn) => {
                let pct = (clamped * 100.0).round().clamp(1.0, 100.0) as i32;
                set_property(
                    conn,
                    GNOME_DEST,
                    GNOME_PATH,
                    GNOME_IFACE,
                    "Brightness",
                    Value::from(pct),
                )
            }
            Self::Kde { conn, max } => {
                let raw = level_to_raw(clamped, (*max).max(1) as u32) as i32;
                conn.call_method(
                    Some(KDE_DEST),
                    KDE_PATH,
                    Some(KDE_IFACE),
                    "setBrightness",
                    &(raw,),
                )
                .map(drop)
                .map_err(|e| e.to_string())
            }
            Self::Logind { conn, device } => {
                let raw = level_to_raw(clamped, device.max);
                conn.call_method(
                    Some(LOGIND_DEST),
                    LOGIND_PATH,
                    Some(LOGIND_IFACE),
                    "SetBrightness",
                    &("backlight", device.name.as_str(), raw),
                )
                .map(drop)
                .map_err(|e| e.to_string())
            }
        }
    }
}

fn run_worker(
    shared: Arc<(Mutex<WorkerState>, Condvar)>,
    on_sync: impl Fn(Option<f32>) + Send + 'static,
) {
    let Some((backend, initial)) = Backend::probe() else {
        tracing::debug!("no display brightness backend available");
        on_sync(None);
        return;
    };
    on_sync(Some(initial));

    let (lock, condvar) = &*shared;
    loop {
        let (target_level, should_refresh) = {
            let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
            while !state.closed && state.pending_set.is_none() && !state.refresh {
                state = condvar.wait(state).unwrap_or_else(|e| e.into_inner());
            }
            if state.closed {
                return;
            }
            let level = state.pending_set.take();
            let refresh = state.refresh;
            state.refresh = false;
            (level, refresh)
        };

        if let Some(level) = target_level
            && let Err(error) = backend.write(level)
        {
            tracing::warn!("failed to set display brightness to {level:.2}: {error}");
        }
        if should_refresh && let Some(current) = backend.read() {
            on_sync(Some(current));
        }
    }
}

fn probe_meridian(conn: &Connection) -> Option<(Backend, f32)> {
    let available: bool = get_property(
        conn,
        MERIDIAN_DEST,
        MERIDIAN_PATH,
        MERIDIAN_IFACE,
        "Available",
    )?;
    if !available {
        return None;
    }
    let level: f64 = get_property(
        conn,
        MERIDIAN_DEST,
        MERIDIAN_PATH,
        MERIDIAN_IFACE,
        "Brightness",
    )?;
    Some((
        Backend::Meridian(conn.clone()),
        clamp_brightness(level as f32),
    ))
}

fn probe_gnome(conn: &Connection) -> Option<(Backend, f32)> {
    let pct: i32 = get_property(conn, GNOME_DEST, GNOME_PATH, GNOME_IFACE, "Brightness")?;
    if pct < 0 {
        return None;
    }
    Some((
        Backend::Gnome(conn.clone()),
        clamp_brightness(pct as f32 / 100.0),
    ))
}

fn probe_kde(conn: &Connection) -> Option<(Backend, f32)> {
    let max = call_kde_i32(conn, "brightnessMax")?;
    let current = call_kde_i32(conn, "brightness")?;
    if max <= 0 || current < 0 {
        return None;
    }
    Some((
        Backend::Kde {
            conn: conn.clone(),
            max,
        },
        clamp_brightness(current as f32 / max as f32),
    ))
}

fn probe_logind(backlight_root: &Path) -> Option<(Backend, f32)> {
    let device = select_backlight_device(backlight_root)?;
    let initial = read_sysfs_level(&device)?;
    let conn = Connection::system().ok()?;
    let _: String = get_property(&conn, LOGIND_DEST, LOGIND_PATH, LOGIND_IFACE, "Id")?;
    Some((Backend::Logind { conn, device }, initial))
}

fn get_property<T>(conn: &Connection, dest: &str, path: &str, iface: &str, prop: &str) -> Option<T>
where
    T: TryFrom<OwnedValue>,
{
    let reply = conn
        .call_method(
            Some(dest),
            path,
            Some(DBUS_PROPS_IFACE),
            "Get",
            &(iface, prop),
        )
        .ok()?;
    let owned: OwnedValue = reply.body().deserialize().ok()?;
    T::try_from(owned).ok()
}

fn set_property(
    conn: &Connection,
    dest: &str,
    path: &str,
    iface: &str,
    prop: &str,
    value: Value<'_>,
) -> Result<(), String> {
    conn.call_method(
        Some(dest),
        path,
        Some(DBUS_PROPS_IFACE),
        "Set",
        &(iface, prop, value),
    )
    .map(drop)
    .map_err(|e| e.to_string())
}

fn call_kde_i32(conn: &Connection, method: &str) -> Option<i32> {
    let reply = conn
        .call_method(Some(KDE_DEST), KDE_PATH, Some(KDE_IFACE), method, &())
        .ok()?;
    reply.body().deserialize::<i32>().ok()
}

fn select_backlight_device(root: &Path) -> Option<BacklightDevice> {
    let entries = fs::read_dir(root).ok()?;
    let mut best: Option<(u8, BacklightDevice)> = None;
    for entry in entries.flatten() {
        let dir = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Some(max) = read_sysfs_u32(&dir.join("max_brightness")).filter(|&m| m > 0) else {
            continue;
        };
        if read_sysfs_u32(&dir.join("brightness")).is_none() {
            continue;
        }
        let rank = backlight_type_rank(&dir);
        let candidate = BacklightDevice { name, dir, max };
        if best.as_ref().is_none_or(|(best_rank, _)| rank > *best_rank) {
            best = Some((rank, candidate));
        }
    }
    best.map(|(_, device)| device)
}

fn backlight_type_rank(dir: &Path) -> u8 {
    match fs::read_to_string(dir.join("type"))
        .ok()
        .as_deref()
        .map(str::trim)
    {
        Some("raw") => 3,
        Some("platform") => 2,
        Some("firmware") => 1,
        _ => 0,
    }
}

fn read_sysfs_level(device: &BacklightDevice) -> Option<f32> {
    let raw = read_sysfs_u32(&device.dir.join("brightness"))?;
    Some(clamp_brightness(raw as f32 / device.max as f32))
}

fn read_sysfs_u32(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse::<u32>().ok()
}

fn level_to_raw(level: f32, max: u32) -> u32 {
    if max <= 1 {
        return max;
    }
    // Never write 0 to sysfs backlights so the screen stays readable.
    (f64::from(clamp_brightness(level)) * f64::from(max))
        .round()
        .clamp(1.0, f64::from(max)) as u32
}

#[cfg(test)]
mod tests {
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
}
