//! `read_lan_ledger`: the capture ledger, keyed by request id.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use super::lan_ledger_entry::LanLedgerEntry;

/// The ledger at `path`, or an empty one when the file is absent or does not
/// decode. Decoding is all-or-nothing: one invalid entry empties the ledger.
pub fn read_lan_ledger(path: &Path) -> HashMap<String, LanLedgerEntry> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
