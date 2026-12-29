// manager_prefs.rs — ManagerPrefs: the manager's prefs sidecar (`<store-stem>-prefs.json`).
//
// One JSON object, `{"retentionWindow": <seconds>, "topologyDefaultView": "<view id>"}`, each
// key optional. Twin of Swift ManagerPrefs. Every write reads the file first and changes
// one key, so setting one preference keeps the other.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// The persisted manager preferences. `None` is an absent key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ManagerPrefs {
    /// The retention window override in seconds; always positive when present.
    pub retention_window: Option<i64>,
    /// The stored topology view id, as written; `TopologyDefaultView::resolve` decides
    /// whether it is still known.
    pub topology_default_view: Option<String>,
}

impl ManagerPrefs {
    /// The sidecar beside the store at `store_path`, named after the store's file stem
    /// (`stats.sqlite` → `stats-prefs.json`), so two stores in one directory keep
    /// separate prefs. A store path with no usable stem uses `moot-mgr-prefs.json`.
    pub fn path_for(store_path: &str) -> PathBuf {
        let store_path = Path::new(store_path);
        let stem = store_path.file_stem().and_then(|s| s.to_str()).unwrap_or("moot-mgr");
        store_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(format!("{stem}-prefs.json"))
    }

    /// Decode the sidecar's bytes. Never fails: absent or undecodable data gives both keys
    /// `None`; a `retentionWindow` that is not a positive whole number (3600 and 3600.0
    /// both read as 3600; a fraction, zero or a negative is dropped), or a
    /// `topologyDefaultView` that is not a string, gives that key `None`.
    pub fn decode(data: Option<&[u8]>) -> Self {
        let Some(Value::Object(map)) = data.and_then(|d| serde_json::from_slice(d).ok()) else {
            return Self::default();
        };
        Self {
            retention_window: map.get("retentionWindow").and_then(whole_seconds).filter(|w| *w > 0),
            topology_default_view: map
                .get("topologyDefaultView")
                .and_then(Value::as_str)
                .map(str::to_string),
        }
    }

    /// The sidecar's bytes: a compact JSON object with sorted keys, holding only the
    /// keys that are present.
    pub fn encoded(&self) -> Vec<u8> {
        let mut map = Map::new();
        if let Some(window) = self.retention_window {
            map.insert("retentionWindow".to_string(), Value::from(window));
        }
        if let Some(view) = &self.topology_default_view {
            map.insert("topologyDefaultView".to_string(), Value::from(view.as_str()));
        }
        Value::Object(map).to_string().into_bytes()
    }

    /// Read the sidecar at `path`; a missing or unreadable file decodes as empty.
    pub fn load(path: &Path) -> Self {
        Self::decode(std::fs::read(path).ok().as_deref())
    }

    /// Read the sidecar at `path`, apply `change`, and write it back. Best effort: a
    /// write failure is logged to stderr and not returned, because the in-memory value
    /// already applies for this run and the file only carries it across a restart.
    pub fn update(path: &Path, change: impl FnOnce(&mut ManagerPrefs)) {
        let mut prefs = Self::load(path);
        change(&mut prefs);
        if let Err(e) = std::fs::write(path, prefs.encoded()) {
            eprintln!("moot-mgr: failed to persist prefs to {path:?}: {e}");
        }
    }
}

/// A JSON number that is a whole number within i64 (an integer, or a finite float with no
/// fraction), else `None`.
fn whole_seconds(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| {
        let f = value.as_f64()?;
        // i64::MAX as f64 rounds up to 2^63, which is out of range, hence `<`.
        (f.is_finite() && f.fract() == 0.0 && f >= i64::MIN as f64 && f < i64::MAX as f64).then_some(f as i64)
    })
}
