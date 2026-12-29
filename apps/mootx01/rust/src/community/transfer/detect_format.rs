//! `detect_format`: the transfer format of an import source.

use std::fs;
use std::path::Path;

use super::moot_json_root::moot_json_root;
use super::transfer_constants::{MOOT_JSON_FORMAT, UNKNOWN_FORMAT};
use super::transfer_format::TransferFormat;

/// `MOOT JSON`, recognized, when the file reads and its top level is a MOOT
/// JSON seed object (`moot_json_root`); `Unknown`, not recognized, for a
/// missing or unreadable file and anything else (Swift `detectFormat`).
pub fn detect_format(path: &Path) -> TransferFormat {
    let recognized = fs::read(path).is_ok_and(|data| moot_json_root(&data).is_some());
    let name = if recognized { MOOT_JSON_FORMAT } else { UNKNOWN_FORMAT };
    TransferFormat { name: name.to_owned(), recognized }
}
