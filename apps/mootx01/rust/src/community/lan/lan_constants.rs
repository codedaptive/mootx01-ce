//! The LAN contract's fixed strings.

/// The policy description, exactly as the contract fixture gives it.
pub const LAN_POLICY_DESCRIPTION: &str =
    "Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served.";

/// The capture ledger in the layout directory, the file Swift's capture
/// coordinator writes; no Rust code writes it.
pub const CAPTURE_LEDGER_FILE: &str = "capture-ledger.json";

#[cfg(test)]
#[path = "lan_constants_tests.rs"]
mod tests;
