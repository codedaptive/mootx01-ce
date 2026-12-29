//! `file_drawer`: file one capture frame into the adapter wing.

use super::storage_failure::storage_failure;
use crate::estate_registry::OpenEstate;
use genius_locus_kit::WriteMode;
use locus_kit::frames::CaptureFrame;

/// File `frame`; a failure is the filing storage-failure reply naming `path`.
pub(super) fn file_drawer(estate: &OpenEstate, frame: CaptureFrame, path: &str, now: i64) -> Result<(), serde_json::Value> {
    let mut coord = estate.coord.lock().unwrap();
    coord.capture_with_mode(&estate.handle, frame, now, WriteMode::Regular)
        .map(|_| ())
        .map_err(|e| storage_failure(&format!("filing {path}"), &e))
}
