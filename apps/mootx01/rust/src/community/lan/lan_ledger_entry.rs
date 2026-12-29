//! `LanLedgerEntry`: one entry of the capture ledger, as the LAN reads it.

use serde::Deserialize;

/// Every field is required; keys the LAN does not read are ignored, so the
/// capture coordinator's entries decode unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LanLedgerEntry {
    #[serde(rename = "recordID")]
    pub record_id: String,
    #[serde(rename = "destinationID")]
    pub destination_id: String,
    pub sensitivity: String,
    #[serde(rename = "exportEligible")]
    pub export_eligible: bool,
    #[serde(rename = "lanEligible")]
    pub lan_eligible: bool,
}

#[cfg(test)]
#[path = "lan_ledger_entry_tests.rs"]
mod tests;
