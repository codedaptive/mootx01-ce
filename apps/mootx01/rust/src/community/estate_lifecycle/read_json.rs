//! `read_json`: reads one community JSON sidecar.

use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

/// An absent or undecodable sidecar reads as `None`.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}
