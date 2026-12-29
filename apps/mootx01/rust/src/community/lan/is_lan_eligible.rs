//! `is_lan_eligible`: whether a ledger entry may be served over the LAN.

use super::lan_ledger_entry::LanLedgerEntry;

/// True only when the sensitivity is below restricted (exactly `normal` or
/// `elevated`) and the entry is both export-eligible and LAN-eligible.
pub fn is_lan_eligible(entry: &LanLedgerEntry) -> bool {
    matches!(entry.sensitivity.as_str(), "normal" | "elevated") && entry.export_eligible && entry.lan_eligible
}

#[cfg(test)]
#[path = "is_lan_eligible_tests.rs"]
mod tests;
