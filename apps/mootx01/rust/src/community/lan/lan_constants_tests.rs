// codechi:test zut
use super::*;

#[test]
fn policy_description_matches_swift() {
    assert_eq!(LAN_POLICY_DESCRIPTION, "Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served.");
}

#[test]
fn capture_ledger_file_matches_swift() {
    assert_eq!(CAPTURE_LEDGER_FILE, "capture-ledger.json");
}
