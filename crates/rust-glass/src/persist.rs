//! Settings that outlive the app: small values saved as JSON files in the
//! configuration folder of the platform, and the size and place of the
//! window. Needs the `persistence` feature.
//!
//! ```no_run
//! use rust_glass::persist;
//!
//! #[derive(Default, serde::Serialize, serde::Deserialize)]
//! #[serde(default)]
//! struct Settings {
//!     volume: f32,
//!     shuffle: bool,
//! }
//!
//! // A missing or unreadable file gives the default.
//! let mut settings: Settings = persist::load("my-app", "settings");
//! settings.volume = 0.8;
//! persist::save("my-app", "settings", &settings).unwrap();
//! ```
//!
//! The window of [`run`](crate::run) restores its size, place and
//! maximized state when [`Options::remember_window`](crate::Options) names
//! the app.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// The folder for the settings of `app`: `%APPDATA%\app` on Windows,
/// `~/Library/Application Support/app` on macOS and
/// `$XDG_CONFIG_HOME/app` or `~/.config/app` elsewhere.
/// `RUST_GLASS_CONFIG_DIR` replaces the platform folder, for tests. `None`
/// in the browser, or when the platform folder is unknown.
pub fn config_dir(app: &str) -> Option<PathBuf> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if let Some(dir) = env("RUST_GLASS_CONFIG_DIR") {
        dir
    } else if cfg!(target_os = "windows") {
        env("APPDATA")?
    } else if cfg!(target_os = "macos") {
        env("HOME")?.join("Library/Application Support")
    } else {
        env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| h.join(".config")))?
    };
    Some(base.join(app))
}

/// The file `name.json` in the folder of `app`.
pub fn path(app: &str, name: &str) -> Option<PathBuf> {
    config_dir(app).map(|d| d.join(format!("{name}.json")))
}

/// Reads `name` of `app`. A missing file gives `T::default()`, and so does
/// a file that does not parse, with a warning in the log.
pub fn load<T: DeserializeOwned + Default>(app: &str, name: &str) -> T {
    path(app, name).and_then(|p| read(&p)).unwrap_or_default()
}

/// Writes `value` as `name` of `app`. The file is replaced in one step, so a
/// crash while saving leaves the old file.
///
/// # Errors
///
/// Returns an error when there is no configuration folder or the file
/// cannot be written.
pub fn save<T: Serialize>(app: &str, name: &str, value: &T) -> Result<(), String> {
    let p = path(app, name).ok_or("no configuration folder on this platform")?;
    write(&p, value)
}

/// Reads a JSON file, or `None` if it is missing or does not parse.
pub fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            log::warn!("{}: {e}", path.display());
            None
        }
    }
}

/// Writes `value` to `path` as JSON through a temporary file, making the
/// folder if needed.
///
/// # Errors
///
/// Returns an error when the folder or the file cannot be written.
pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(err)?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(err)?;
    std::fs::rename(&tmp, path).map_err(err)
}

/// Size, place and state of a window, as the window of
/// [`run`](crate::run) saves them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct WindowState {
    /// Inner size in points.
    pub size: (f32, f32),
    /// Outer position in physical pixels, where the platform tells it.
    pub position: Option<(i32, i32)>,
    /// Whether the window was maximized.
    pub maximized: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, PartialEq, Serialize, serde::Deserialize)]
    #[serde(default)]
    struct Settings {
        volume: f32,
        name: String,
    }

    #[test]
    fn files_round_trip_and_bad_files_give_defaults() {
        let dir = std::env::temp_dir().join(format!("rust-glass-persist-{}", std::process::id()));
        let file = dir.join("app/settings.json");
        let s = Settings { volume: 0.5, name: "glass".into() };
        write(&file, &s).unwrap();
        assert_eq!(read::<Settings>(&file), Some(s));
        // Fields a file leaves out keep their defaults.
        std::fs::write(&file, r#"{ "volume": 0.25 }"#).unwrap();
        assert_eq!(read::<Settings>(&file), Some(Settings { volume: 0.25, name: String::new() }));
        // A broken file reads as nothing, and a missing one too.
        std::fs::write(&file, "{ not json").unwrap();
        assert_eq!(read::<Settings>(&file), None);
        assert_eq!(read::<Settings>(&dir.join("missing.json")), None);
        let state = WindowState { size: (900.0, 600.0), position: Some((40, 80)), maximized: false };
        write(&dir.join("window.json"), &state).unwrap();
        assert_eq!(read::<WindowState>(&dir.join("window.json")), Some(state));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
